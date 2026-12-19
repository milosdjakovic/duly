// ISO 3166-1 alpha-2 codes. Names come from the system (Intl.DisplayNames), in the user's language.
const CODES =
	"AD AE AF AG AI AL AM AO AQ AR AS AT AU AW AX AZ BA BB BD BE BF BG BH BI BJ BL BM BN BO BQ BR BS BT BV BW BY BZ " +
	"CA CC CD CF CG CH CI CK CL CM CN CO CR CU CV CW CX CY CZ DE DJ DK DM DO DZ EC EE EG EH ER ES ET FI FJ FK FM FO FR " +
	"GA GB GD GE GF GG GH GI GL GM GN GP GQ GR GS GT GU GW GY HK HM HN HR HT HU ID IE IL IM IN IO IQ IR IS IT JE JM JO JP " +
	"KE KG KH KI KM KN KP KR KW KY KZ LA LB LC LI LK LR LS LT LU LV LY MA MC MD ME MF MG MH MK ML MM MN MO MP MQ MR MS MT MU MV MW MX MY MZ " +
	"NA NC NE NF NG NI NL NO NP NR NU NZ OM PA PE PF PG PH PK PL PM PN PR PS PT PW PY QA RE RO RS RU RW " +
	"SA SB SC SD SE SG SH SI SJ SK SL SM SN SO SR SS ST SV SX SY SZ TC TD TF TG TH TJ TK TL TM TN TO TR TT TV TW TZ " +
	"UA UG UM US UY UZ VA VC VE VG VI VN VU WF WS XK YE YT ZA ZM ZW";

export const COUNTRY_CODES: readonly string[] = CODES.split(" ");

/** The EU's member states, for ID label suggestions. */
export const EU: readonly string[] =
	"AT BE BG HR CY CZ DK EE FI FR DE GR HU IE IT LV LT LU MT NL PL PT RO SK SI ES SE".split(" ");

function names(type: "region" | "currency" | "language", locale?: string) {
	try {
		return new Intl.DisplayNames(locale ? [locale] : undefined, { type, fallback: "code" });
	} catch {
		return null;
	}
}

export function countryName(code: string, locale?: string): string {
	return names("region", locale)?.of(code) ?? code;
}

/** Every country as `{ value: "RS", label: "Serbia", hint: "RS" }`, sorted by name. */
export function countryItems(locale?: string) {
	const sorter = new Intl.Collator(locale);
	return COUNTRY_CODES.map((code) => ({
		value: code,
		label: countryName(code, locale),
		hint: code,
	})).sort((a, b) => sorter.compare(a.label, b.label));
}

/** A language code's name: "en" English, "sr" Serbian (Latin), as the app's built-in Serbian is. */
export function languageName(code: string, locale?: string): string {
	if (code.trim().toLowerCase() === "sr") return "Serbian (Latin)";
	try {
		return names("language", locale)?.of(code.trim()) ?? code;
	} catch {
		return code; // not a code the system can name, like "Deutsch!"
	}
}

const FALLBACK_CURRENCIES =
	"AUD BAM CAD CHF CNY CZK DKK EUR GBP HUF JPY MKD NOK NZD PLN RON RSD SEK TRY USD".split(" ");

/** ISO 4217 codes the system knows (all of them on current systems), sorted. */
export function currencyCodes(): string[] {
	const intl = Intl as typeof Intl & { supportedValuesOf?: (key: string) => string[] };
	const codes = intl.supportedValuesOf?.("currency") ?? FALLBACK_CURRENCIES;
	return [...codes].sort();
}

export function currencyName(code: string, locale?: string): string {
	return names("currency", locale)?.of(code) ?? code;
}

/** Every currency as `{ value: "EUR", label: "EUR · Euro" }`, by code. */
export function currencyItems(locale?: string) {
	return currencyCodes().map((code) => ({
		value: code,
		label: `${code} · ${currencyName(code, locale)}`,
	}));
}
