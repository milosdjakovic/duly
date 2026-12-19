//! Invoice PDFs (decision 0024): Typst as a library with a small world of our own. One template,
//! the invoice as `/data.json`, any images it names, and the bundled fonts, so a PDF looks the
//! same on every machine. The preview is the same document rendered to page images.

pub mod data;
pub mod invoice;
pub mod labels;
pub mod statement;
#[cfg(test)]
pub(crate) mod tests;

use std::collections::HashMap;
use std::sync::LazyLock;

use chrono::{Datelike, NaiveDate};
use typst::diag::{FileError, FileResult, Severity, SourceDiagnostic};
use typst::foundations::{Bytes, Datetime};
use typst::syntax::{FileId, RootedPath, Source, VirtualPath, VirtualRoot};
use typst::text::{Font, FontBook};
use typst::utils::LazyHash;
use typst::{Library, LibraryExt, World, WorldExt};
use typst_layout::PagedDocument;

/// The app's own template, used when the vault has none of the name asked for.
pub const DEFAULT_TEMPLATE: &str = include_str!("pdf/default.typ");

/// Why a PDF couldn't be made. The message is Typst's own, with the line it points at.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
#[error("{0}")]
pub struct PdfError(pub String);

/// Fonts bundled with the app (Inter, SIL Open Font License, `fonts/Inter-LICENSE.txt`).
static FONTS: LazyLock<(LazyHash<FontBook>, Vec<Font>)> = LazyLock::new(|| {
    let files: [&'static [u8]; 5] = [
        include_bytes!("../fonts/Inter-Regular.ttf"),
        include_bytes!("../fonts/Inter-Italic.ttf"),
        include_bytes!("../fonts/Inter-Medium.ttf"),
        include_bytes!("../fonts/Inter-SemiBold.ttf"),
        include_bytes!("../fonts/Inter-Bold.ttf"),
    ];
    let fonts: Vec<Font> = files
        .into_iter()
        .flat_map(|data| Font::iter(Bytes::new(data)))
        .collect();
    (LazyHash::new(FontBook::from_fonts(&fonts)), fonts)
});

static LIBRARY: LazyLock<LazyHash<Library>> = LazyLock::new(|| LazyHash::new(Library::default()));

/// What a template is compiled with: its source, the data and any other files it reads (images),
/// each by its path from the root, e.g. `/logo.png`.
pub struct Input<'a> {
    pub template: &'a str,
    pub data: &'a serde_json::Value,
    pub files: &'a [(String, Vec<u8>)],
    /// What Typst's `datetime.today()` gives; the clock is passed in, never read here.
    pub today: NaiveDate,
}

fn file_id(path: &str) -> Option<FileId> {
    let vpath = VirtualPath::new(path).ok()?;
    Some(FileId::new(RootedPath::new(VirtualRoot::Project, vpath)))
}

struct InvoiceWorld {
    main: Source,
    files: HashMap<FileId, Bytes>,
    today: NaiveDate,
}

impl InvoiceWorld {
    fn new(input: &Input) -> Result<Self, PdfError> {
        let id = |p: &str| file_id(p).ok_or_else(|| PdfError(format!("invalid file name {p}")));
        let main = Source::new(id("/main.typ")?, input.template.to_owned());
        let mut files = HashMap::new();
        let data = serde_json::to_vec(input.data).map_err(|e| PdfError(e.to_string()))?;
        files.insert(id("/data.json")?, Bytes::new(data));
        for (path, bytes) in input.files {
            files.insert(id(path)?, Bytes::new(bytes.clone()));
        }
        Ok(Self {
            main,
            files,
            today: input.today,
        })
    }
}

impl World for InvoiceWorld {
    fn library(&self) -> &LazyHash<Library> {
        &LIBRARY
    }

    fn book(&self) -> &LazyHash<FontBook> {
        &FONTS.0
    }

    fn main(&self) -> FileId {
        self.main.id()
    }

    fn source(&self, id: FileId) -> FileResult<Source> {
        if id == self.main.id() {
            return Ok(self.main.clone());
        }
        let bytes = self.file(id)?;
        let text = std::str::from_utf8(&bytes).map_err(|_| FileError::InvalidUtf8)?;
        Ok(Source::new(id, text.to_owned()))
    }

    fn file(&self, id: FileId) -> FileResult<Bytes> {
        if id == self.main.id() {
            return Ok(Bytes::from_string(self.main.clone()));
        }
        self.files
            .get(&id)
            .cloned()
            .ok_or_else(|| FileError::NotFound(id.vpath().get_without_slash().into()))
    }

    fn font(&self, index: usize) -> Option<Font> {
        FONTS.1.get(index).cloned()
    }

    fn today(&self, _offset: Option<typst::foundations::Duration>) -> Option<Datetime> {
        let d = self.today;
        Datetime::from_ymd(
            d.year(),
            d.month().try_into().ok()?,
            d.day().try_into().ok()?,
        )
    }
}

fn describe(world: &InvoiceWorld, errors: &[SourceDiagnostic]) -> String {
    errors
        .iter()
        .filter(|d| d.severity == Severity::Error)
        .map(|d| {
            let line = d.span.id().and_then(|id| {
                let source = world.source(id).ok()?;
                let range = world.range(d.span)?;
                Some(source.lines().byte_to_line(range.start)? + 1)
            });
            match line {
                Some(n) => format!("line {n}: {}", d.message),
                None => d.message.to_string(),
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn compile(input: &Input) -> Result<PagedDocument, PdfError> {
    let world = InvoiceWorld::new(input)?;
    typst::compile::<PagedDocument>(&world)
        .output
        .map_err(|errors| PdfError(describe(&world, &errors)))
}

/// The PDF file's bytes.
pub fn render_pdf(input: &Input) -> Result<Vec<u8>, PdfError> {
    let document = compile(input)?;
    typst_pdf::pdf(&document, &typst_pdf::PdfOptions::default()).map_err(|errors| {
        PdfError(
            errors
                .iter()
                .map(|e| e.message.to_string())
                .collect::<Vec<_>>()
                .join("\n"),
        )
    })
}

/// Each page as a PNG, `scale` pixels per point (2 is sharp on a retina screen).
pub fn render_pages(input: &Input, scale: f32) -> Result<Vec<Vec<u8>>, PdfError> {
    let document = compile(input)?;
    let options = typst_render::RenderOptions {
        pixel_per_pt: f64::from(scale).into(),
        ..Default::default()
    };
    document
        .pages()
        .iter()
        .map(|page| {
            typst_render::render(page, &options)
                .encode_png()
                .map_err(|e| PdfError(e.to_string()))
        })
        .collect()
}

/// Each page's width and height in points (for tests and checks).
#[cfg(test)]
pub fn page_sizes(input: &Input) -> Result<Vec<(f64, f64)>, PdfError> {
    Ok(compile(input)?
        .pages()
        .iter()
        .map(|page| {
            let size = page.frame.size();
            (size.x.to_pt(), size.y.to_pt())
        })
        .collect())
}

/// The text on each page, line by line in reading order (for tests and checks).
#[cfg(test)]
pub fn page_texts(input: &Input) -> Result<Vec<String>, PdfError> {
    use typst::layout::{Frame, FrameItem, Point};
    fn walk(frame: &Frame, at: Point, out: &mut Vec<(f64, f64, String)>) {
        for (pos, item) in frame.items() {
            let p = at + *pos;
            match item {
                FrameItem::Group(g) => walk(&g.frame, p, out),
                FrameItem::Text(t) => out.push((p.y.to_pt(), p.x.to_pt(), t.text.to_string())),
                _ => {}
            }
        }
    }
    let document = compile(input)?;
    Ok(document
        .pages()
        .iter()
        .map(|page| {
            let mut runs = Vec::new();
            walk(&page.frame, Point::zero(), &mut runs);
            runs.sort_by(|a, b| {
                a.0.round()
                    .total_cmp(&b.0.round())
                    .then(a.1.total_cmp(&b.1))
            });
            let mut lines: Vec<(f64, String)> = Vec::new();
            for (y, _, text) in runs {
                match lines.last_mut() {
                    Some((ly, line)) if (*ly - y).abs() < 2.0 => {
                        if !line.ends_with(' ') && !text.starts_with(' ') {
                            line.push(' ');
                        }
                        line.push_str(&text);
                    }
                    _ => lines.push((y, text)),
                }
            }
            lines
                .into_iter()
                .map(|(_, l)| l)
                .collect::<Vec<_>>()
                .join("\n")
        })
        .collect())
}

/// A run of text where it sits on the page: left edge and baseline in points, and its size.
#[cfg(test)]
#[derive(Debug, Clone)]
pub struct Run {
    pub x: f64,
    pub y: f64,
    pub size: f64,
    pub text: String,
}

/// A horizontal rule: `y`, from `x`, to `x`, in points.
#[cfg(test)]
pub type Rule = (f64, f64, f64);

/// One page: its text runs and its rules.
#[cfg(test)]
pub type PageLayout = (Vec<Run>, Vec<Rule>);

/// Each page's text runs and its horizontal rules (`y`, from `x`, to `x`), in points (for tests
/// of the layout: what lines up with what, and where lines are drawn).
#[cfg(test)]
pub fn page_layout(input: &Input) -> Result<Vec<PageLayout>, PdfError> {
    use typst::layout::{Frame, FrameItem, Point};
    use typst::visualize::Geometry;
    type Rules = Vec<(f64, f64, f64)>;
    fn walk(frame: &Frame, at: Point, runs: &mut Vec<Run>, rules: &mut Rules) {
        for (pos, item) in frame.items() {
            let p = at + *pos;
            match item {
                FrameItem::Group(g) => walk(&g.frame, p, runs, rules),
                FrameItem::Text(t) => runs.push(Run {
                    x: p.x.to_pt(),
                    y: p.y.to_pt(),
                    size: t.size.to_pt(),
                    text: t.text.to_string(),
                }),
                FrameItem::Shape(shape, _) => {
                    if let Geometry::Line(end) = shape.geometry
                        && end.y.to_pt().abs() < 0.01
                        && end.x.to_pt().abs() > 0.01
                    {
                        let (a, b) = (p.x.to_pt(), (p.x + end.x).to_pt());
                        rules.push((p.y.to_pt(), a.min(b), a.max(b)));
                    }
                }
                _ => {}
            }
        }
    }
    let document = compile(input)?;
    Ok(document
        .pages()
        .iter()
        .map(|page| {
            let (mut runs, mut rules) = (Vec::new(), Vec::new());
            walk(&page.frame, Point::zero(), &mut runs, &mut rules);
            (runs, rules)
        })
        .collect())
}

#[cfg(test)]
mod engine_tests {
    use super::*;
    use serde_json::json;

    fn input<'a>(template: &'a str, data: &'a serde_json::Value) -> Input<'a> {
        Input {
            template,
            data,
            files: &[],
            today: NaiveDate::from_ymd_opt(2026, 12, 8).unwrap(),
        }
    }

    #[test]
    fn a_template_reads_the_data_and_makes_a_pdf_and_pages() {
        let data = json!({ "number": "AS-39/2026" });
        let template =
            "#let d = json(\"/data.json\")\n#set text(font: \"Inter\")\nInvoice #d.number";
        let pdf = render_pdf(&input(template, &data)).unwrap();
        assert!(pdf.starts_with(b"%PDF-"));
        let pages = render_pages(&input(template, &data), 1.0).unwrap();
        assert_eq!(pages.len(), 1);
        assert!(pages[0].starts_with(b"\x89PNG"));
    }

    #[test]
    fn a_mistake_in_a_template_says_where() {
        let data = json!({});
        let err = render_pdf(&input("ok\n#let x = (", &data)).unwrap_err();
        assert!(err.0.starts_with("line 2: "), "{}", err.0);
    }
}
