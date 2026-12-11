//! Merging a record into the TOML document it came from, so hand edits survive a save.
//!
//! Three documents take part:
//! - `target`: the file as it is now (after migration). Edited in place.
//! - `known`: what Duly understood from that file (decoded, then encoded again).
//! - `new`: the record being saved, encoded.
//!
//! Rules, applied per table, recursively:
//! - A key in `known` but not in `new` was cleared by Duly. Values are removed; for tables only
//!   the known keys inside are removed, and the table goes only if nothing unknown is left in it.
//!   Comment lines above a removed key move to the next key.
//! - A key in `target` but not in `known` is unknown to Duly: kept as is.
//! - A key in `new`: tables merge recursively; equal values keep their formatting; changed values
//!   are replaced in place, so comments above and after them stay.
//! - Arrays of tables (`[[lines]]`, `x = [{…}]`) match elements, not positions: an element equal
//!   to one Duly read keeps that element's unknown keys and comments wherever it moves; edited
//!   elements pair with the remaining read elements in order; added elements start fresh.

use toml_edit::{Array, ArrayOfTables, Item, Table, TableLike, Value};

pub(crate) fn merge(target: &mut Table, known: Option<&Table>, new: &Table) {
    merge_tables(target, known.map(|t| t as &dyn TableLike), new);
}

fn merge_tables(target: &mut dyn TableLike, known: Option<&dyn TableLike>, new: &dyn TableLike) {
    if let Some(known) = known {
        for (key, known_item) in known.iter() {
            if !new.contains_key(key) {
                remove_known(target, key, known_item);
            }
        }
    }
    for (key, new_item) in new.iter() {
        let known_item = known.and_then(|k| k.get(key));
        let Some(current) = target.get_mut(key) else {
            target.insert(key, detached(new_item.clone()));
            continue;
        };
        if let (Some(cur), Some(new_t)) = (current.as_table_like_mut(), new_item.as_table_like()) {
            merge_tables(cur, known_item.and_then(Item::as_table_like), new_t);
            continue;
        }
        if merge_table_arrays(current, known_item, new_item) {
            continue;
        }
        replace(current, new_item);
    }
}

/// Replaces an item in place: the key and its comments stay, only the value changes.
fn replace(current: &mut Item, new: &Item) {
    match (current.as_value(), new.as_value()) {
        (Some(cur), Some(new_v)) if same_value(cur, new_v) => {}
        (Some(cur), _) => {
            // A value slot (possibly inside an inline table) must stay a value.
            let Ok(mut value) = new.clone().into_value() else {
                return;
            };
            *value.decor_mut() = cur.decor().clone();
            *current = Item::Value(value);
        }
        (None, _) => *current = detached(new.clone()),
    }
}

/// Removes what Duly knew under `key`. Unknown keys inside a cleared table survive.
fn remove_known(target: &mut dyn TableLike, key: &str, known: &Item) {
    if let (Some(cur), Some(known_t)) = (
        target.get_mut(key).and_then(Item::as_table_like_mut),
        known.as_table_like(),
    ) {
        for (k, item) in known_t.iter() {
            remove_known(cur, k, item);
        }
        if !cur.is_empty() {
            return;
        }
    }
    move_comments_to_next(target, key);
    target.remove(key);
}

/// Before `key` is removed: comment lines above it go to the key after it, so a comment that
/// introduces a block (or heads the file) isn't lost with the first key of that block.
fn move_comments_to_next(target: &mut dyn TableLike, key: &str) {
    let Some(comment) = target
        .key(key)
        .and_then(|k| k.leaf_decor().prefix())
        .and_then(|p| p.as_str())
        .filter(|p| p.contains('#'))
        .map(str::to_owned)
    else {
        return;
    };
    let keys: Vec<String> = target.iter().map(|(k, _)| k.to_owned()).collect();
    let Some(next) = keys
        .iter()
        .position(|k| k == key)
        .and_then(|i| keys.get(i + 1))
    else {
        return;
    };
    let is_table = matches!(target.get(next), Some(Item::Table(_)));
    if is_table {
        if let Some(Item::Table(t)) = target.get_mut(next) {
            let rest = t
                .decor()
                .prefix()
                .and_then(|p| p.as_str())
                .unwrap_or("")
                .to_owned();
            t.decor_mut().set_prefix(format!("{comment}{rest}"));
        }
    } else if let Some(mut k) = target.key_mut(next) {
        let rest = k
            .leaf_decor()
            .prefix()
            .and_then(|p| p.as_str())
            .unwrap_or("")
            .to_owned();
        k.leaf_decor_mut().set_prefix(format!("{comment}{rest}"));
    }
}

/// Merges arrays of tables by matching elements (see the module docs). Returns false when either
/// side isn't an array of tables, and the caller replaces the value.
fn merge_table_arrays(current: &mut Item, known: Option<&Item>, new: &Item) -> bool {
    let Some(new_tables) = tables(new) else {
        return false;
    };
    let known_tables = known.and_then(tables).unwrap_or_default();
    let pairs = pair_elements(&known_tables, &new_tables);

    match current {
        Item::ArrayOfTables(arr) => {
            // `known` came from this array, so known index i is target element i.
            let old: Vec<Table> = arr.iter().cloned().collect();
            let mut out = ArrayOfTables::new();
            for (n, new_t) in new_tables.iter().enumerate() {
                match pairs[n].and_then(|i| old.get(i).map(|t| (i, t))) {
                    Some((i, t)) => {
                        let mut t = t.clone();
                        merge_tables(&mut t, known_tables.get(i).copied(), *new_t);
                        out.push(t);
                    }
                    None => out.push(fresh_table(*new_t)),
                }
            }
            relayout(&old, &mut out);
            *arr = out;
            true
        }
        Item::Value(Value::Array(arr)) => {
            if !arr.iter().all(Value::is_inline_table) {
                return false;
            }
            let old: Vec<Value> = arr.iter().cloned().collect();
            let mut out: Array = arr.clone();
            out.clear();
            for (n, new_t) in new_tables.iter().enumerate() {
                match pairs[n].and_then(|i| old.get(i).map(|v| (i, v))) {
                    Some((i, v)) => {
                        let mut v = v.clone();
                        if let Some(t) = v.as_inline_table_mut() {
                            merge_tables(t, known_tables.get(i).copied(), *new_t);
                        }
                        out.push_formatted(v);
                    }
                    None => {
                        let t = fresh_table(*new_t).into_inline_table();
                        out.push(t);
                    }
                }
            }
            *arr = out;
            true
        }
        _ => false,
    }
}

/// toml_edit prints `[[x]]` blocks by their document position, not by array order: give the
/// output elements the original slots' positions in order, and the slot's blank-line spacing
/// unless a comment travels with the element.
fn relayout(old: &[Table], out: &mut ArrayOfTables) {
    let mut positions: Vec<isize> = old.iter().filter_map(Table::position).collect();
    positions.sort_unstable();
    for (i, t) in out.iter_mut().enumerate() {
        t.set_position(positions.get(i).copied());
        let has_comment = |t: &Table| {
            t.decor()
                .prefix()
                .and_then(|p| p.as_str())
                .is_some_and(|p| p.contains('#'))
        };
        if let Some(slot) = old.get(i)
            && !has_comment(t)
            && !has_comment(slot)
        {
            let spacing = slot.decor().prefix().cloned();
            if let Some(spacing) = spacing {
                t.decor_mut().set_prefix(spacing);
            }
        }
    }
}

/// For each new element, the index of the known element it continues, if any: first exact
/// matches, then the remaining known elements in order for edited elements.
fn pair_elements(known: &[&dyn TableLike], new: &[&dyn TableLike]) -> Vec<Option<usize>> {
    let known_plain: Vec<_> = known.iter().map(|t| plain_table(*t)).collect();
    let mut used = vec![false; known.len()];
    let mut pairs = vec![None; new.len()];
    for (n, new_t) in new.iter().enumerate() {
        let plain = plain_table(*new_t);
        if let Some(i) = (0..known.len()).find(|&i| !used[i] && known_plain[i] == plain) {
            used[i] = true;
            pairs[n] = Some(i);
        }
    }
    // Then by identity: an edited element whose id (`slug`, `id`, or `client` + `service`) is a
    // known element's continues that one, wherever it moved, so its comments follow it.
    let known_ids: Vec<_> = known.iter().map(|t| identity(*t)).collect();
    for (n, new_t) in new.iter().enumerate() {
        if pairs[n].is_some() {
            continue;
        }
        let Some(id) = identity(*new_t) else { continue };
        if let Some(i) = (0..known.len()).find(|&i| !used[i] && known_ids[i].as_ref() == Some(&id))
        {
            used[i] = true;
            pairs[n] = Some(i);
        }
    }
    let mut leftover = (0..known.len()).filter(|&i| !used[i]);
    let edited = pairs.iter().filter(|p| p.is_none()).count();
    let removed = used.iter().filter(|u| !**u).count();
    // Pair edited elements with leftovers only when the counts say "edited", not "added and
    // removed": with more new than leftover elements we can't tell which is which.
    if edited <= removed {
        for p in pairs.iter_mut().filter(|p| p.is_none()) {
            *p = leftover.next();
        }
    }
    pairs
}

/// What names an element of a list of records, if it has such keys.
fn identity(t: &dyn TableLike) -> Option<String> {
    let text = |k: &str| t.get(k).and_then(|v| v.as_str());
    for key in ["slug", "id"] {
        if let Some(v) = text(key) {
            return Some(format!("{key}={v}"));
        }
    }
    Some(format!(
        "client={}\u{0}service={}",
        text("client")?,
        text("service")?
    ))
}

fn tables(item: &Item) -> Option<Vec<&dyn TableLike>> {
    match item {
        Item::ArrayOfTables(a) => Some(a.iter().map(|t| t as &dyn TableLike).collect()),
        Item::Value(Value::Array(a)) if !a.is_empty() => a
            .iter()
            .map(|v| v.as_inline_table().map(|t| t as &dyn TableLike))
            .collect(),
        _ => None,
    }
}

fn fresh_table(t: &dyn TableLike) -> Table {
    let mut out = Table::new();
    for (k, item) in t.iter() {
        out.insert(k, detached(item.clone()));
    }
    out
}

/// The table as plain data, for comparing elements regardless of formatting.
fn plain_table(t: &dyn TableLike) -> Option<toml::Table> {
    t.iter()
        .map(|(k, item)| plain_item(item).map(|v| (k.to_owned(), v)))
        .collect()
}

fn plain_item(item: &Item) -> Option<toml::Value> {
    match item {
        Item::None => None,
        Item::Value(v) => plain_value(v),
        Item::Table(t) => plain_table(t).map(toml::Value::Table),
        Item::ArrayOfTables(a) => a
            .iter()
            .map(|t| plain_table(t).map(toml::Value::Table))
            .collect::<Option<Vec<_>>>()
            .map(toml::Value::Array),
    }
}

fn plain_value(v: &Value) -> Option<toml::Value> {
    let mut v = v.clone();
    v.decor_mut().clear();
    let mut table: toml::Table = format!("v = {v}\n").parse().ok()?;
    table.remove("v")
}

/// Same TOML value, whatever the formatting (quotes, spacing, comments).
fn same_value(a: &Value, b: &Value) -> bool {
    match (plain_value(a), plain_value(b)) {
        (Some(a), Some(b)) => a == b,
        _ => false,
    }
}

/// An item copied from another document: drop its table positions so it is placed after the
/// target's existing tables instead of at a position that belonged to the other document.
fn detached(mut item: Item) -> Item {
    match &mut item {
        Item::Table(t) => clear_positions(t),
        Item::ArrayOfTables(a) => a.iter_mut().for_each(clear_positions),
        _ => {}
    }
    item
}

fn clear_positions(table: &mut Table) {
    table.set_position(None);
    for (_, item) in table.iter_mut() {
        match item {
            Item::Table(t) => clear_positions(t),
            Item::ArrayOfTables(a) => a.iter_mut().for_each(clear_positions),
            _ => {}
        }
    }
}
