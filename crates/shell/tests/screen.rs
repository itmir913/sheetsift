//! **화면이 바탕과 결합되어 있는가.**
//!
//! 화면은 TypeScript 라 `cargo test` 가 실행할 수 없다. 그래서 **소스를 글자로
//! 판독한다** — 여기서 판정하는 것들은 불일치해도 오류가 발생하지 않고, 화면에
//! 상이한 것이 그럴듯하게 표시되는 방향으로 묵시적으로 진행되기 때문이다.
//!
//! **보전 대상을 탐색하지 못하면 통과가 아니라 실패다.** 파일 명칭이 변경되거나
//! 탐색하는 문구가 소멸하면, 아무것도 판정하지 못하는 검사가 묵시적으로
//! 통과한다. 그래서 의도적으로 훼손한 입력을 투입해 실제로 중단하는지도 동일한
//! 파일에서 판정한다.

/* ── 오류 코드 사전 ──────────────────────────────────────────────── */

const ERROR_RS: &str = include_str!("../../core/src/error.rs");
/// 데스크톱 껍질이 자체로 발생시키는 코드. 바탕은 파일 시스템을 인지하지 않아
/// 파일을 판독하지 못한 사유를 진술할 수단이 부재하다.
const DESK_RS: &str = include_str!("../../desk/src/error.rs");
const CODES_TS: &str = include_str!("../../../web/src/i18n/codes.ts");
const MESSAGES_TS: &str = include_str!("../../../web/src/i18n/messages.ko.ts");

/// 겹이 오류를 문자로조차 변환하지 못한 위치에서 발생시키는 코드. 바탕의 enum
/// 에는 부재하고 `sheetsift-wasm` 의 껍질이 생성한다.
const SHELL_ONLY: &str = "UNKNOWN";

/// 화면이 수용해야 하는 코드 전부 — 바탕의 것과 데스크톱 껍질의 것.
///
/// **화면은 단일 벌이다.** 브라우저에서 구동하든 창에서 구동하든 동일한 사전이
/// 문구를 부여하므로, 일방만 발생시키는 코드도 거기 한 행이 존재해야 한다.
fn every_code() -> Vec<String> {
    let mut all = backend_codes(ERROR_RS);
    all.extend(backend_codes(DESK_RS));
    all
}

/// `ErrorCode` 의 변종 명칭을 serde 가 반출하는 문자로. `#[serde(rename_all =
/// "SCREAMING_SNAKE_CASE")]` 와 동일한 규칙이다.
fn screaming(variant: &str) -> String {
    let mut out = String::new();
    for (i, c) in variant.char_indices() {
        if c.is_ascii_uppercase() && i > 0 {
            out.push('_');
        }
        out.push(c.to_ascii_uppercase());
    }
    out
}

/// 바탕의 상자 파일. **기본에 포함되는 기능**을 판독한다.
const CORE_TOML: &str = include_str!("../../core/Cargo.toml");

/// 바탕의 `default = [...]` 에 기재된 기능들.
fn default_features(toml: &str) -> Vec<String> {
    let Some(line) = toml.lines().find(|l| l.trim_start().starts_with("default = [")) else {
        return Vec::new();
    };
    line.split('"').skip(1).step_by(2).map(str::to_string).collect()
}

/// `error.rs` 의 `ErrorCode` 변종들을 탐색한다.
///
/// `#[cfg(feature = ...)]` 이 부착된 것은 **그 기능이 기본에 포함될 때만** 산정한다.
/// 이 저장소의 앱은 기본으로 수령하므로 기본에 포함되는 층의 코드는 화면에 도달할
/// 수 있고, 그 문구를 기재해야 한다. 기본에 부재하는 층은 이 앱이 활성화하지
/// 않으므로 그 코드가 enum 에 애초에 부재하다 — 문구를 요구하면 영영 출현할 수 없는
/// 문구를 기재하게 된다.
fn backend_codes(src: &str) -> Vec<String> {
    backend_codes_with(src, &default_features(CORE_TOML))
}

fn backend_codes_with(src: &str, enabled: &[String]) -> Vec<String> {
    let from = match src.find("pub enum ErrorCode {") {
        Some(at) => at,
        None => return Vec::new(),
    };
    let body = &src[from..];
    let to = body.find("\n}").unwrap_or(body.len());
    let mut out = Vec::new();
    // 직전에 부착된 기능. 변종 하나에만 작용한다.
    let mut gate: Option<String> = None;
    for line in body[..to].lines().skip(1).map(str::trim) {
        if let Some(rest) = line.strip_prefix("#[cfg(feature = \"") {
            gate = rest.split('"').next().map(str::to_string);
            continue;
        }
        /* **주석은 변종이 아니다.** 행이 쉼표로 종결하는지만 판정하면, 쉼표로
           끝나는 문서 주석 한 행이 변종으로 산정되어 「화면 목록에 부재하는
           코드」로 중단된다 — 수정한 사람은 자신이 무엇을 훼손했는지 규명하지
           못한다. */
        if line.starts_with("//") {
            continue;
        }
        if !line.ends_with(',') {
            continue;
        }
        let on = gate.take().is_none_or(|f| enabled.contains(&f));
        if on {
            out.push(screaming(line.trim_end_matches(',')));
        }
    }
    out
}

/// `codes.ts` 의 `ERROR_CODES` 에 기재된 문자들.
///
/// 행마다 하나씩 기재되어 있으나 **행을 산정하지 않는다.** 한 행에 복수가
/// 기재되어도 동일하게 판독해야 한다 — 서식을 변경하는 시점에 검사가 "목록이
/// 공백이다" 로 중단되면, 수정한 사람은 자신이 무엇을 훼손했는지 규명하지
/// 못한다.
fn listed_codes(src: &str) -> Vec<String> {
    let from = match src.find("export const ERROR_CODES = [") {
        Some(at) => at,
        None => return Vec::new(),
    };
    let body = &src[from..];
    let to = body.find("] as const;").unwrap_or(body.len());
    // 따옴표 쌍을 순차 추출한다. 코드 형태(대문자와 밑줄)인 것만 존치해, 주석에
    // 따옴표가 혼입되어도 목록이 증가하지 않는다.
    body[..to]
        .split('"')
        .skip(1)
        .step_by(2)
        .filter(|s| !s.is_empty() && s.chars().all(|c| c.is_ascii_uppercase() || c == '_'))
        .map(str::to_string)
        .collect()
}

/// 사전(`messages.ko.ts`)이 문구를 기재한 코드들.
///
/// 값이 **다음 행으로 이월된 것도 산정한다.** 장문은 행을 이월하는데, 동일한
/// 행에 따옴표가 존재하는 것만 산정하면 그러한 행이 "문구가 부재한다" 로
/// 포착된다 — 정상인 사전을 두고 검사가 중단되는 쪽이라, 누구도 신뢰하지 않게
/// 된다.
fn spoken_codes(src: &str) -> Vec<String> {
    let lines: Vec<&str> = src.lines().map(str::trim).collect();
    let mut found = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        let Some((name, rest)) = line.split_once(':') else { continue };
        if name.is_empty() || !name.chars().all(|c| c.is_ascii_uppercase() || c == '_') {
            continue;
        }
        // 값이 존재해야 문구다. 동일한 행에 부재하면 직후 행에 존재해야 한다.
        let here = rest.trim();
        let said = if here.is_empty() {
            lines.get(i + 1).is_some_and(|n| n.starts_with('"'))
        } else {
            here.starts_with('"')
        };
        if said {
            found.push(name.to_string());
        }
    }
    found
}

#[test]
fn the_sources_are_there_to_look_at() {
    assert!(
        !backend_codes(ERROR_RS).is_empty(),
        "바탕의 ErrorCode 를 탐색하지 못했습니다 — 검사가 실명한 것입니다"
    );
    assert!(
        !backend_codes(DESK_RS).is_empty(),
        "데스크톱 껍질의 ErrorCode 를 탐색하지 못했습니다 — 검사가 실명한 것입니다"
    );
    assert!(
        !listed_codes(CODES_TS).is_empty(),
        "화면의 ERROR_CODES 를 탐색하지 못했습니다 — 검사가 실명한 것입니다"
    );
    assert!(
        !spoken_codes(MESSAGES_TS).is_empty(),
        "화면의 문구 사전을 탐색하지 못했습니다 — 검사가 실명한 것입니다"
    );
}

/// **바탕이 발생시킬 수 있는 코드가 화면 목록에 전부 존재하는가.**
///
/// 누락되면 그 코드가 도달하는 시점에 화면에 코드 문자가 그대로 표시된다. 오류는 발생하지 않는다.
#[test]
fn the_screen_lists_every_backend_code() {
    let listed = listed_codes(CODES_TS);
    let missing: Vec<String> = every_code().into_iter().filter(|c| !listed.contains(c)).collect();
    assert!(missing.is_empty(), "화면 목록에 부재하는 코드가 존재합니다: {missing:?}");
}

/// 화면 목록에 **바탕에 부재하는 코드**가 잔존하지 않는가. 명칭을 변경한 시점에
/// 구 명칭이 사전에 그대로 잔존하면, 그 행은 영구히 화면에 표시될 수 없다.
#[test]
fn the_screen_lists_nothing_the_backend_cannot_send() {
    let backend = every_code();
    let extra: Vec<String> = listed_codes(CODES_TS)
        .into_iter()
        .filter(|c| c != SHELL_ONLY && !backend.contains(c))
        .collect();
    assert!(extra.is_empty(), "바탕에 부재하는 코드가 화면 목록에 존재합니다: {extra:?}");
}

/// **목록에 존재하는 코드마다 문구가 존재하는가.** 하나라도 공백이면 그 시점에 코드가 표시된다.
#[test]
fn every_listed_code_has_something_to_say() {
    let spoken = spoken_codes(MESSAGES_TS);
    let silent: Vec<String> =
        listed_codes(CODES_TS).into_iter().filter(|c| !spoken.contains(c)).collect();
    assert!(silent.is_empty(), "문구가 부재하는 코드가 존재합니다: {silent:?}");
}

/* 하기 셋은 **이 검사가 실제로 차단하는지**를 판정한다. 글자를 판독하는 검사는
   자체가 실명해도 묵시적이다. */

#[test]
fn the_check_catches_a_code_the_screen_never_heard_of() {
    let doctored = "pub enum ErrorCode {\n    DbQueryFailed,\n    BrandNewThing,\n}\n";
    let found = backend_codes(doctored);
    assert_eq!(found, ["DB_QUERY_FAILED", "BRAND_NEW_THING"]);
    assert!(!listed_codes(CODES_TS).contains(&found[1]));
}

/// **쉼표로 종결하는 문서 주석을 변종으로 산정하지 않는다.** 산정하면 코드를
/// 하나 추가하며 주석을 기재한 사람이 「화면 목록에 부재하는 코드」로 중단되고,
/// 그 진술은 자신이 훼손한 것을 지시하지 않는다.
#[test]
fn the_check_does_not_mistake_a_comment_for_a_variant() {
    let doctored = "pub enum ErrorCode {
    /// 사유가 둘이다 — 하나, 둘,
    DbQueryFailed,
    // 행 주석도 변종이 아니다,
    After,
}
";
    assert_eq!(backend_codes(doctored), ["DB_QUERY_FAILED", "AFTER"]);
}

/// 기본에 포함되는 층의 코드는 산정하고, 기본에 부재하는 층의 코드는 산정하지 않는다.
#[test]
fn the_check_counts_only_what_the_default_build_can_send() {
    let doctored = "pub enum ErrorCode {
    DbQueryFailed,
    #[cfg(feature = \"on\")]
    Gated,
                        #[cfg(feature = \"off\")]
    Hidden,
    After,
}
";
    let found = backend_codes_with(doctored, &["on".to_string()]);
    assert_eq!(found, ["DB_QUERY_FAILED", "GATED", "AFTER"]);
    assert!(
        !default_features(CORE_TOML).is_empty(),
        "바탕의 기본 기능을 탐색하지 못했습니다 — 검사가 실명한 것입니다"
    );
}

#[test]
fn the_check_catches_a_code_with_no_words_for_it() {
    let doctored = r#"export const ERROR_CODES = ["DB_QUERY_FAILED", "NOBODY_WROTE_THIS"] as const;"#;
    let listed = listed_codes(doctored);
    assert_eq!(listed, ["DB_QUERY_FAILED", "NOBODY_WROTE_THIS"]);
    let spoken = spoken_codes(MESSAGES_TS);
    assert!(spoken.contains(&listed[0]));
    assert!(!spoken.contains(&listed[1]));
}

#[test]
fn the_check_reads_a_dictionary_line() {
    let doctored = "  SHEET_EMPTY: \"헤더 행이 부재합니다.\",\n  notACode: \"x\",\n";
    assert_eq!(spoken_codes(doctored), ["SHEET_EMPTY"]);
}

/// 행을 이월한 문구도 판독하는가. 판독하지 못하면 **정상인 사전을 두고 검사가
/// 중단된다** — 1회 그렇게 발생하면 누구도 그 검사를 신뢰하지 않는다.
#[test]
fn the_check_reads_a_message_wrapped_onto_the_next_line() {
    let doctored = "  SHEET_ENCODING_UNKNOWN:\n    \"문자 표기를 판별하지 못했습니다.\",\n";
    assert_eq!(spoken_codes(doctored), ["SHEET_ENCODING_UNKNOWN"]);
}

/// 값이 부재하는 행은 문구가 아니다. 그것까지 산정하면 공백 항목을 포착하지 못한다.
#[test]
fn the_check_does_not_count_a_code_with_nothing_after_it() {
    assert_eq!(spoken_codes("  SHEET_EMPTY:\n\n  OTHER: \"x\",\n"), ["OTHER"]);
}

/* ── 고정 가능한 열 수 ──────────────────────────────────────────── */

const LAYOUT_TS: &str = include_str!("../../../packages/sheetsift-ui/src/composables/useColumnLayout.ts");
const GRID_CSS: &str = include_str!("../../../packages/sheetsift-ui/src/styles/grid.css");

/// 화면이 고정 가능하다고 판단하는 열 수(`MAX_PIN`).
fn max_pin(src: &str) -> Option<usize> {
    let at = src.find("export const MAX_PIN = ")?;
    src[at..].split('=').nth(1)?.trim().trim_end_matches(';').split(';').next()?.trim().parse().ok()
}

/// `grid.css` 가 실제로 고정하는 번호의 수.
fn pin_rules(src: &str) -> usize {
    let mut seen: Vec<&str> = Vec::new();
    for (_, rest) in src.match_indices("[data-pin=\"").map(|(i, _)| (i, &src[i + 11..])) {
        if let Some(n) = rest.split('"').next() {
            if n.chars().all(|c| c.is_ascii_digit()) && !n.is_empty() && !seen.contains(&n) {
                seen.push(n);
            }
        }
    }
    seen.len()
}

/// **고정한다고 선언하고 유실되지 않는가.**
///
/// 규칙이 부재하는 번호는 묵시적으로 유실된다. 단추는 작동하고 수치도 상승하는데
/// 열만 고정되지 않는다 — 어디에서도 오류가 발생하지 않는다.
#[test]
fn the_screen_cannot_pin_more_columns_than_the_css_holds() {
    let declared = max_pin(LAYOUT_TS).expect("MAX_PIN 을 탐색하지 못했습니다 — 검사가 실명한 것입니다");
    let rules = pin_rules(GRID_CSS);
    assert!(rules > 0, "grid.css 에서 고정 규칙을 탐색하지 못했습니다 — 검사가 실명한 것입니다");
    assert!(
        declared <= rules,
        "MAX_PIN 은 {declared} 인데 grid.css 가 고정하는 번호는 {rules} 개뿐입니다"
    );
}

#[test]
fn the_check_catches_a_pin_the_css_does_not_hold() {
    assert_eq!(max_pin("export const MAX_PIN = 9;\n"), Some(9));
    assert_eq!(pin_rules("[data-pin=\"0\"] {} [data-pin=\"1\"] {} [data-pin=\"0\"] {}"), 2);
}

/* ── 표 글자 크기의 두 벌 ───────────────────────────────────────── */

const TABLE_FONT_TS: &str = include_str!("../../../packages/sheetsift-ui/src/composables/useTableFont.ts");

/// `.dg { --dg-font: 16px }` 의 `16`. 규칙 블록 내부에서만 탐색한다.
fn css_default_font(css: &str) -> Option<u32> {
    let block = &css[css.find("\n.dg {")?..];
    let block = &block[..block.find('}')?];
    let v = block.split("--dg-font:").nth(1)?.split(';').next()?.trim();
    v.strip_suffix("px")?.trim().parse().ok()
}

/// `DEFAULT_TABLE_FONT` 의 값.
fn ts_default_font(ts: &str) -> Option<u32> {
    let at = ts.find("export const DEFAULT_TABLE_FONT")?;
    ts[at..].split('=').nth(1)?.split(';').next()?.trim().parse().ok()
}

/// `TABLE_FONT_STEPS` 의 단계.
fn ts_font_steps(ts: &str) -> Vec<u32> {
    let Some(at) = ts.find("export const TABLE_FONT_STEPS") else { return vec![] };
    let Some(open) = ts[at..].find('[') else { return vec![] };
    let rest = &ts[at + open + 1..];
    let Some(close) = rest.find(']') else { return vec![] };
    rest[..close].split(',').filter_map(|n| n.trim().parse().ok()).collect()
}

/// 글자에 비례해야 하는 셀 규칙의 `padding`·`gap`·`flex` 에 `rem` 이 부재하는가.
/// 하나라도 `rem` 이면 그만큼은 글자 크기와 무관한 고정 px 라, 16px 에서 측정한
/// 열 폭이 작은 글자에서 부족해 헤더가 절단된다(14px 에서 실측으로 확인).
fn rem_in_proportional_rules(css: &str) -> Vec<String> {
    let mut bad = Vec::new();
    /* 줄바꿈을 켠 표의 규칙도 산정한다 — 여백이 그쪽에 한 벌 더 존재하므로,
       열거하지 않으면 그 블록만 수호 밖에 배치된다. */
    for sel in [
        ".dg-hcell",
        ".dg-cell",
        ".dg-fcell",
        ".dg-sortmark",
        ".dg-skeleton",
        ".dg-finput",
        ".dg-fwrap",
        ".dg-fbtn",
        ".dg[data-wrap=\"true\"] .dg-row",
        ".dg[data-wrap=\"true\"] .dg-cell",
    ] {
        let head = format!("\n{sel} {{");
        let Some(at) = css.find(&head) else {
            bad.push(format!("{sel}: 규칙을 탐색하지 못했습니다"));
            continue;
        };
        let body = &css[at..];
        let body = &body[..body.find('}').unwrap_or(body.len())];
        for line in body.lines() {
            let l = line.trim();
            let prop = ["padding", "gap", "flex", "width", "height"].iter().any(|p| l.starts_with(&format!("{p}:")));
            if prop && l.contains("rem") {
                bad.push(format!("{sel}: {l}"));
            }
        }
    }
    bad
}

/// **측정 셀의 글자 크기와 기본 크기가 같은가.** 갈라지면 측정한 폭이 화면의 글자와
/// 불일치하는데 어디에서도 오류가 발생하지 않는다.
#[test]
fn the_css_default_font_is_the_default_the_screen_starts_at() {
    let css = css_default_font(GRID_CSS).expect("grid.css 의 --dg-font 를 탐색하지 못했습니다 — 검사가 실명한 것입니다");
    let ts = ts_default_font(TABLE_FONT_TS).expect("DEFAULT_TABLE_FONT 를 탐색하지 못했습니다 — 검사가 실명한 것입니다");
    assert_eq!(css, ts, "grid.css 는 {css}px, useTableFont.ts 는 {ts}px 입니다");
    assert!(ts_font_steps(TABLE_FONT_TS).contains(&ts), "기본 크기가 단계 배열에 부재합니다");
}

#[test]
fn the_check_catches_a_default_font_that_drifted() {
    assert_eq!(css_default_font("\n.dg {\n  --dg-font: 18px;\n  x: y;\n}\n"), Some(18));
    assert_eq!(css_default_font("\n.dg {\n  x: y;\n}\n"), None);
    assert_eq!(ts_default_font("export const DEFAULT_TABLE_FONT: TableFontPx = 16;\n"), Some(16));
    assert_eq!(ts_font_steps("export const TABLE_FONT_STEPS = [14, 16, 18] as const;"), [14, 16, 18]);
    assert!(ts_font_steps("nothing").is_empty());
}

#[test]
fn the_cells_scale_with_the_font() {
    let bad = rem_in_proportional_rules(GRID_CSS);
    assert!(bad.is_empty(), "글자에 비례하지 않는 단위가 남았습니다: {bad:?}");
}

#[test]
fn the_check_catches_a_cell_that_stopped_scaling() {
    let css = "\n.dg-hcell {\n  padding: 0.5em 0.625rem;\n}\n";
    let bad = rem_in_proportional_rules(css);
    assert!(bad.iter().any(|b| b.contains("padding: 0.5em 0.625rem")), "{bad:?}");
    /* 규칙을 탐색하지 못한 것도 실패로 센다. */
    assert!(bad.iter().any(|b| b.contains("탐색하지 못했습니다")));
}

/* ── 말미 필러 ──────────────────────────────────────────────────── */

/// 셀이 복수 트랙을 점유하는 선언. `grid-column`·`grid-column-start`·`grid-column-end`·`grid-area`
/// 의 값에 `span` 또는 `-1`(최종 선까지)이 출현하면 산정한다. 주석 내부의 문자열도 산정한다(엄격한 측).
///
/// 최종 셀이 말미 `1fr` 트랙까지 점유하던 구 구조가 재현되면, 받는 앱의 `width: max-content`
/// 에서 장문의 값 하나가 행 폭을 폭주시킨다. 그 구조는 필러(`.dg-fill`)가 대체했다.
fn grid_column_spans(css: &str) -> Vec<String> {
    let mut found = Vec::new();
    for prop in ["grid-column:", "grid-column-start:", "grid-column-end:", "grid-area:"] {
        for (i, _) in css.match_indices(prop) {
            let Some(decl) = css[i..].split([';', '}']).next() else { continue };
            let value = &decl[prop.len()..];
            if value.contains("span") || value.contains("-1") {
                found.push(decl.trim().to_string());
            }
        }
    }
    found
}

/// CSS 에서 주석(`/* … */`)을 제거한다. 주석 내부의 `:`·`{` 가 선언·선택자의 판독을 교란하지 않게 한다.
fn strip_css_comments(css: &str) -> String {
    let mut out = String::with_capacity(css.len());
    let mut rest = css;
    while let Some(i) = rest.find("/*") {
        out.push_str(&rest[..i]);
        match rest[i..].find("*/") {
            Some(j) => rest = &rest[i + j + 2..],
            None => return out,
        }
    }
    out.push_str(rest);
    out
}

/// 선택자에 `.dg-fill` 을 포함하는 **모든** 규칙에서 폭을 발생시키는 선언 중 값이 `0` 이 아닌 것.
/// 그러한 규칙이 하나도 부재하면 `None`.
///
/// 산정하는 것: `padding*`·`margin*`·`border*`·`width`·`min-width`·`inline-size`·`min-inline-size`
/// 선언, 그리고 의사 요소(`::before`·`::after`)의 `content` — 내용이 발생하면 max-content 가 0 을 초과한다.
/// 주석을 제거한 뒤 판독하고, 다른 규칙의 값을 필러의 것으로 판독하지 않는다.
fn fill_width_decls(css: &str) -> Option<Vec<String>> {
    let css = strip_css_comments(css);
    let widening = |p: &str| {
        ["padding", "margin", "border"].iter().any(|k| p.starts_with(k))
            || ["width", "min-width", "inline-size", "min-inline-size"].contains(&p)
    };
    let mut seen = false;
    let mut bad = Vec::new();
    let mut rest = css.as_str();
    while let Some(open) = rest.find('{') {
        let selector = rest[..open].rsplit(['}', ';']).next().unwrap_or("").trim();
        /* `@media`·`@supports` 는 블록에 진입만 한다 — 내부의 규칙을 개별 판정한다. */
        if selector.starts_with('@') {
            rest = &rest[open + 1..];
            continue;
        }
        let Some(close) = rest[open..].find('}') else { break };
        let body = &rest[open + 1..open + close];
        rest = &rest[open + close + 1..];
        if !selector.split(',').any(|s| s.contains(".dg-fill")) {
            continue;
        }
        seen = true;
        let pseudo = selector.contains(":before") || selector.contains(":after"); // `::` 와 구 표기 `:` 를 모두 포괄한다.
        for (p, v) in body.split(';').filter_map(|d| d.split_once(':')).map(|(p, v)| (p.trim(), v.trim())) {
            if (widening(p) && v != "0") || (pseudo && p == "content" && v != "none") {
                bad.push(format!("{selector} {{ {p}: {v} }}"));
            }
        }
    }
    seen.then_some(bad)
}

/// 최종 헤더 셀의 손잡이를 내부(`right: 0`)에 배치하는 규칙의 선택자. 필러가 최종 자식이므로
/// 최종 헤더 셀은 종단에서 제2위다 — 선택자가 `:last-child` 로 회귀하면 필러를 지정해 무효가 되고,
/// 손잡이가 표 외부로 3px 이탈한다.
const LAST_HANDLE_RULE: &str = ".dg-hcell:nth-last-child(2) .dg-resize {";

fn last_handle_right(css: &str) -> Option<String> {
    let block = &css[css.find(LAST_HANDLE_RULE)?..];
    let block = &block[..block.find('}')?];
    Some(block.split("right:").nth(1)?.split(';').next()?.trim().to_string())
}

#[test]
fn no_cell_spans_the_trailing_track() {
    assert!(GRID_CSS.contains(".dg-fill"), "grid.css 에서 `.dg-fill` 을 탐색하지 못했습니다 — 검사가 실명한 것입니다");
    let bad = grid_column_spans(GRID_CSS);
    assert!(bad.is_empty(), "셀이 말미 트랙을 점유합니다(필러가 점유해야 합니다): {bad:?}");
}

#[test]
fn the_check_catches_a_cell_that_spans_the_trailing_track() {
    let bad = grid_column_spans(
        ".a { grid-column: span 2; }\n.b { grid-column-end: span 2; }\n.c { grid-column: 3 / -1; }\n.d { grid-area: 1 / 3 / 2 / -1; }",
    );
    assert_eq!(bad.len(), 4, "{bad:?}");
    assert!(grid_column_spans(".a { grid-column: 1 / 3; grid-column-start: 2; }").is_empty());
}

#[test]
fn the_row_filler_adds_no_width() {
    let bad = fill_width_decls(GRID_CSS)
        .expect("grid.css 의 `.dg-fill` 블록을 탐색하지 못했습니다 — 검사가 실명한 것입니다");
    assert!(bad.is_empty(), "필러가 폭을 발생시키면 행 폭이 다시 증가합니다: {bad:?}");
}

#[test]
fn the_check_catches_a_filler_that_gained_width() {
    let bad = fill_width_decls(
        "\n.dg-fill {\n  padding: 0;\n  padding-left: 0.5em;\n  border-right: 1px solid;\n  min-width: 2em;\n  margin-inline: 0;\n}\n",
    )
    .unwrap();
    assert_eq!(bad.len(), 3, "{bad:?}");
    /* 정확 일치가 아닌 선택자·두 번째 블록·의사 요소도 판정한다. */
    let bad = fill_width_decls(concat!(
        ".dg-fill { padding: 0; }\n",
        ".dg-fill[data-hvars] { padding-left: 1em; }\n",
        ".dg[data-wrap=\"true\"] .dg-row > .dg-fill { margin-left: 2px; }\n",
        ".dg-fill { width: 3em; }\n",
        ".dg-fill::before { content: \"x\"; }\n",
        ".dg-fill:after { content: \"y\"; }\n",
        "@media print {\n  .dg-fill { border: 1px solid; }\n}\n",
    ))
    .unwrap();
    assert_eq!(bad.len(), 6, "{bad:?}");
    /* 주석 내부의 `:` 가 직후의 선언을 은폐하지 않는다. */
    let bad = fill_width_decls(".dg-fill { /* 폭: 0 */ padding-left: 1em; }").unwrap();
    assert_eq!(bad.len(), 1, "{bad:?}");
    /* 다른 규칙의 값을 필러의 것으로 판독하지 않는다. */
    assert_eq!(fill_width_decls(".dg-fill { min-width: 0; }\n.x { padding: 3px; }").unwrap(), Vec::<String>::new());
    assert_eq!(fill_width_decls(".x { padding: 0; }"), None);
}

#[test]
fn the_last_handle_stays_inside_the_table() {
    let v = last_handle_right(GRID_CSS)
        .expect("grid.css 에서 최종 헤더 셀의 손잡이 규칙을 탐색하지 못했습니다 — 선택자가 변경되었는지 확인하십시오");
    assert_eq!(v, "0");
}

#[test]
fn the_check_catches_a_handle_rule_that_lost_its_selector() {
    assert_eq!(last_handle_right(".dg-hcell:last-child .dg-resize {\n  right: 0;\n}"), None);
    assert_eq!(last_handle_right(".dg-hcell:nth-last-child(2) .dg-resize {\n  right: -3px;\n}").as_deref(), Some("-3px"));
}

/* ── 표를 전환하는 속성의 두 벌 ─────────────────────────────────── */

const GRID_TABLE_VUE: &str = include_str!("../../../packages/sheetsift-ui/src/components/GridTable.vue");

/// `grid.css` 가 표 전체를 전환하는 데 사용하는 속성 명칭들(`.dg[data-…="true"]`).
///
/// 줄바꿈(`data-wrap`)·열을 끄는 중(`data-dragging`)이 그러한 전환이다. 값으로
/// 분기하는 셀 단위 속성(`[data-kind]`·`[data-pin]`)은 `.dg` 에 부착되지 않으므로
/// 산정하지 않는다.
fn css_grid_switches(css: &str) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for (i, _) in css.match_indices(".dg[data-") {
        let rest = &css[i + ".dg[".len()..];
        let Some(name) = rest.split('=').next() else { continue };
        if name.is_empty() || !name.chars().all(|c| c.is_ascii_lowercase() || c == '-') {
            continue;
        }
        if !found.contains(&name.to_string()) {
            found.push(name.to_string());
        }
    }
    found.sort();
    found
}

/// `GridTable.vue` 가 부착하는 속성 명칭들(`:data-…=`).
fn vue_bound_attrs(src: &str) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for (i, _) in src.match_indices(":data-") {
        let rest = &src[i + 1..];
        let Some(name) = rest.split('=').next() else { continue };
        if !name.chars().all(|c| c.is_ascii_lowercase() || c == '-') {
            continue;
        }
        if !found.contains(&name.to_string()) {
            found.push(name.to_string());
        }
    }
    found.sort();
    found
}

/// **표를 전환하는 속성이 화면과 CSS 양측에 존재하는가.**
///
/// 두 벌이다 — 한쪽의 명칭을 변경하면 토글은 작동하고 보관도 되는데 표만 변하지
/// 않는다. 어디에서도 오류가 발생하지 않는 부류라 실행하는 시험이 발견하지 못한다.
#[test]
fn every_switch_the_css_reads_is_one_the_screen_attaches() {
    let switches = css_grid_switches(GRID_CSS);
    assert!(
        !switches.is_empty(),
        "grid.css 에서 `.dg[data-…]` 전환을 탐색하지 못했습니다 — 검사가 실명한 것입니다"
    );
    let bound = vue_bound_attrs(GRID_TABLE_VUE);
    let missing: Vec<&String> = switches.iter().filter(|a| !bound.contains(a)).collect();
    assert!(
        missing.is_empty(),
        "grid.css 가 판독하는 속성을 GridTable.vue 가 부착하지 않습니다: {missing:?} (부착하는 것: {bound:?})"
    );
}

#[test]
fn the_check_catches_a_switch_the_screen_stopped_attaching() {
    assert_eq!(
        css_grid_switches(".dg[data-wrap=\"true\"] .dg-row {}
.dg[data-wrap=\"true\"] .dg-cell {}
"),
        ["data-wrap"]
    );
    /* 셀 단위 속성은 `.dg` 에 부착되지 않으므로 산정하지 않는다. */
    assert!(css_grid_switches(".dg-cell[data-kind=\"number\"] {}").is_empty());
    assert_eq!(vue_bound_attrs("<div :data-wrap=\"wrap || undefined\">"), ["data-wrap"]);
    /* 명칭이 갈라진 상태를 탐지하는가. */
    let switches = css_grid_switches(".dg[data-nowrap=\"true\"] .dg-row {}");
    let bound = vue_bound_attrs("<div :data-wrap=\"wrap\">");
    assert!(switches.iter().any(|a| !bound.contains(a)));
}

/// CSS 가 판독하는 **셀 단위** 전환(`.dg-cell[…]` · `.dg-hcell[…]` · `.dg-fcell[…]` · `.rd-pair[…]`).
///
/// 표 단위 전환(`.dg[data-…]`)은 [`css_grid_switches`] 가 별도로 산정한다. 그쪽이 셀 단위를
/// 의도적으로 제외하므로, 셀 단위는 여기에서 센다.
///
/// **주석 안의 문자열도 산정한다**(이 계열은 주석을 제거하지 않는다). 그래서 `grid.css` 가
/// 주석으로만 언급하는 이름(`.dg-fcell[data-fvars]` — 실제 규칙은 제품의 `header-tint.css` 다)도
/// 수호의 대상이 된다. 그 주석을 삭제하면 그 속성이 조용히 수호 밖으로 이탈한다.
///
/// **행 상세의 줄(`.rd-pair[…]`)도 동일한 부류다.** 그 줄은 표의 셀이 아니나 전환의 사정이
/// 같다 — 열의 색(`data-cvars`)과 묶음의 경계(`data-run`)를 속성으로 받고, 명칭이 갈라지면
/// 띠가 조용히 엉뚱한 자리에서 끊기거나 색을 입힐 자리가 소멸한다.
fn css_cell_switches(css: &str) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for prefix in [".dg-cell[data-", ".dg-hcell[data-", ".dg-fcell[data-", ".rd-pair[data-"] {
        for (i, _) in css.match_indices(prefix) {
            let rest = &css[i + prefix.len() - "data-".len()..];
            let Some(name) = rest.split(['=', ']']).next() else { continue };
            if name.is_empty() || !name.chars().all(|c| c.is_ascii_lowercase() || c == '-') {
                continue;
            }
            if !found.contains(&name.to_string()) {
                found.push(name.to_string());
            }
        }
    }
    found.sort();
    found
}

/// **셀을 전환하는 속성이 화면과 CSS 양측에 존재하는가.**
///
/// 표 단위 전환과 동일한 부류의 결함이다 — 한쪽에만 명칭이 잔존하면 규칙이 영구히
/// 정합하지 않는데 빌드도 시험도 침묵한다. 민짜 칸(`data-bare`)처럼 셀 단위로만
/// 작동하는 전환은 표 단위 검사가 산정하지 않으므로 이 시험이 필요하다.
#[test]
fn every_cell_switch_the_css_reads_is_one_the_screen_attaches() {
    let switches = css_cell_switches(GRID_CSS);
    assert!(
        !switches.is_empty(),
        "grid.css 에서 `.dg-cell[data-…]` 전환을 탐색하지 못했습니다 — 검사가 실명한 것입니다"
    );
    let bound = vue_bound_attrs(GRID_TABLE_VUE);
    let missing: Vec<&String> = switches.iter().filter(|a| !bound.contains(a)).collect();
    assert!(
        missing.is_empty(),
        "grid.css 가 셀에서 판독하는 속성을 GridTable.vue 가 부착하지 않습니다: {missing:?} (부착하는 것: {bound:?})"
    );
}

#[test]
fn the_cell_check_catches_a_switch_the_screen_stopped_attaching() {
    assert_eq!(css_cell_switches(".dg-cell[data-bare] {}"), ["data-bare"]);
    assert_eq!(css_cell_switches(".dg-hcell[data-bare] .dg-sortmark {}"), ["data-bare"]);
    /* 행 상세의 줄도 센다. 띠의 색과 묶음의 경계가 거기로 들어온다. */
    assert_eq!(css_cell_switches(".rd-pair[data-run] {}"), ["data-run"]);
    /* 표 단위 전환은 산정하지 않는다 — 그쪽은 `css_grid_switches` 의 몫이다. */
    assert!(css_cell_switches(".dg[data-wrap=\"true\"] .dg-row {}").is_empty());
    /* 명칭이 갈라진 상태를 탐지하는가. */
    let switches = css_cell_switches(".dg-cell[data-naked] {}");
    let bound = vue_bound_attrs("<div :data-bare=\"col.bare ? '' : undefined\">");
    assert!(switches.iter().any(|a| !bound.contains(a)));
}

/* ── 경계의 두 벌 ───────────────────────────────────────────────── */

const BOOK_WASM: &str = include_str!("../../../web/src/lib/book.wasm.ts");
const BOOK_TAURI: &str = include_str!("../../../web/src/lib/book.tauri.ts");

/// `export` 로 반출하는 명칭들. 함수·클래스·구조·상수를 전부 수용한다.
fn exported(src: &str) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for line in src.lines().map(str::trim) {
        let Some(rest) = line.strip_prefix("export ") else { continue };
        let rest = rest.strip_prefix("async ").unwrap_or(rest);
        let Some(after) = ["function ", "class ", "interface ", "const ", "type "]
            .iter()
            .find_map(|k| rest.strip_prefix(k))
        else {
            continue;
        };
        let name: String =
            after.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
        if !name.is_empty() && !found.contains(&name) {
            found.push(name);
        }
    }
    found.sort();
    found
}

/// 클래스가 반출하는 정적 메서드와 인스턴스 메서드 명칭.
fn methods(src: &str) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for line in src.lines().map(str::trim) {
        let line = line.strip_prefix("static ").unwrap_or(line);
        let line = line.strip_prefix("async ").unwrap_or(line);
        let Some((head, _)) = line.split_once('(') else { continue };
        if head.is_empty() || !head.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
            continue;
        }
        if ["if", "for", "while", "catch", "switch", "return", "constructor"].contains(&head) {
            continue;
        }
        if !found.contains(&head.to_string()) {
            found.push(head.to_string());
        }
    }
    found.sort();
    found
}

#[test]
fn the_two_boundaries_are_there_to_look_at() {
    assert!(!exported(BOOK_WASM).is_empty(), "브라우저 벌의 반출을 탐색하지 못했습니다 — 검사가 실명한 것입니다");
    assert!(!exported(BOOK_TAURI).is_empty(), "창 벌의 반출을 탐색하지 못했습니다 — 검사가 실명한 것입니다");
    assert!(!methods(BOOK_WASM).is_empty(), "메서드를 탐색하지 못했습니다 — 검사가 실명한 것입니다");
}

/// **경계의 두 벌이 동일한 것을 반출하는가.**
///
/// 화면은 `sheetsift-book` 이라는 명칭으로 반입하고 어느 쪽인지 인지하지
/// 않는다. 일방에만 존재하는 문이 발생하면 **그 벌에서만 화면이 중단되고**,
/// 타입 검사는 기준으로 삼은 일방만 참조하므로 통과한다.
#[test]
fn both_boundaries_export_the_same_things() {
    assert_eq!(exported(BOOK_WASM), exported(BOOK_TAURI), "경계의 두 벌이 상이한 것을 반출합니다");
}

/// 문 명칭도 동일해야 한다. 반출하는 것이 동일해도 그 내부가 상이하면 동일한
/// 사안이 발생한다.
#[test]
fn both_boundaries_offer_the_same_doors() {
    let wasm = methods(BOOK_WASM);
    let tauri = methods(BOOK_TAURI);
    let only_wasm: Vec<&String> = wasm.iter().filter(|m| !tauri.contains(m)).collect();
    let only_tauri: Vec<&String> = tauri.iter().filter(|m| !wasm.contains(m)).collect();
    assert!(
        only_wasm.is_empty() && only_tauri.is_empty(),
        "일방에만 존재하는 문이 있습니다 — 브라우저: {only_wasm:?}, 창: {only_tauri:?}"
    );
}

/// 그 검사가 실제로 차단하는지 판정한다.
#[test]
fn the_check_catches_a_door_on_only_one_side() {
    let doctored = "export function onlyHere(): void {}\n";
    assert_eq!(exported(doctored), ["onlyHere"]);
    assert!(!exported(BOOK_WASM).contains(&"onlyHere".to_string()));
}

/* ── 창틀의 경계 ───────────────────────────────────────────────────
   자료의 경계와 **동일한 분업의 둘째 쌍**이다. 창 단추와 「지금 데스크톱인가」가 여기로만
   통과하고, 화면은 `sheetsift-shell` 이라는 명칭으로 반입해 어느 쪽인지 인지하지 않는다. */

const SHELL_WEB: &str = include_str!("../../../web/src/lib/shell.web.ts");
const SHELL_TAURI: &str = include_str!("../../../web/src/lib/shell.tauri.ts");
const CAPABILITIES: &str = include_str!("../../tauri/capabilities/default.json");
const TAURI_CONF: &str = include_str!("../../tauri/tauri.conf.json");
const APP_VUE: &str = include_str!("../../../web/src/App.vue");

#[test]
fn the_two_window_frames_are_there_to_look_at() {
    assert!(
        !exported(SHELL_WEB).is_empty() && !exported(SHELL_TAURI).is_empty(),
        "창틀 경계의 반출을 탐색하지 못했습니다 — 검사가 실명한 것입니다"
    );
}

/// **창틀 경계의 두 벌이 동일한 것을 반출하는가.** 자료의 경계와 동일한 사유다 — 일방에만
/// 존재하는 반출은 **그 벌에서만 화면이 중단되고**, 타입 검사는 기준으로 삼은 일방
/// (`tsconfig.app.json` 의 `paths`)만 참조하므로 통과한다.
#[test]
fn both_window_frames_export_the_same_things() {
    assert_eq!(
        exported(SHELL_WEB),
        exported(SHELL_TAURI),
        "창틀 경계의 두 벌이 상이한 것을 반출합니다"
    );
}

/// `@tauri-apps/…` 를 반입하는 `web/src` 의 파일 명칭들.
fn tauri_importers() -> Vec<String> {
    let at = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../web/src");
    let mut found = Vec::new();
    let mut stack = vec![at];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else { continue };
        for e in entries.flatten() {
            let p = e.path();
            if p.is_dir() {
                stack.push(p);
                continue;
            }
            let ext = p.extension().and_then(|s| s.to_str()).unwrap_or("");
            if !["ts", "vue"].contains(&ext) {
                continue;
            }
            let Ok(src) = std::fs::read_to_string(&p) else { continue };
            if src.contains("\"@tauri-apps/") || src.contains("'@tauri-apps/") {
                found.push(p.file_name().unwrap().to_string_lossy().to_string());
            }
        }
    }
    found.sort();
    found
}

/// **`@tauri-apps` 를 반입하는 위치가 경계 둘뿐인가.**
///
/// 화면이 그 꾸러미를 직접 반입하면 **브라우저 묶음에 함께 적재되고**, 그 환경에서 호출하는
/// 시점에 중단된다. 별칭(`vite.config.ts`)은 경계 파일만 교체하므로 경계 밖의 반입은 양쪽
/// 묶음에 그대로 남는다. 묶음에 무엇이 적재되었는지는 타입 검사도 시험도 판정하지 못한다.
#[test]
fn only_the_two_boundaries_reach_for_tauri() {
    let importers = tauri_importers();
    assert!(
        !importers.is_empty(),
        "`@tauri-apps` 의 반입을 탐색하지 못했습니다 — 검사가 실명한 것입니다"
    );
    assert_eq!(
        importers,
        ["book.tauri.ts", "shell.tauri.ts"],
        "경계 밖에서 `@tauri-apps` 를 반입합니다 — 브라우저 묶음에 적재됩니다"
    );
}

/// **창 단추가 브라우저에서 묘사되지 않는가.**
///
/// 조용히 보이는 쪽이 가장 흔한 결함이다 — 브라우저에서 단추가 보이고 눌러도 아무 작업도
/// 수행하지 않는데 오류가 발생하지 않는다. 그래서 두 가지를 본다: 브라우저 벌이 거짓을
/// 반출하는가, 그리고 화면이 그것으로 가리는가.
#[test]
fn the_window_buttons_are_hidden_in_a_browser() {
    assert!(
        SHELL_WEB.contains("IS_DESKTOP: boolean = false"),
        "브라우저 벌이 `IS_DESKTOP` 을 거짓으로 반출하지 않습니다"
    );
    assert!(
        SHELL_TAURI.contains("IS_DESKTOP: boolean = true"),
        "창 벌이 `IS_DESKTOP` 을 참으로 반출하지 않습니다"
    );
    /* 화면은 「데스크톱인가」를 직접 보지 않는다 — 운영체제가 제목 표시줄을 그리는 창(맥)
       에서도 거짓이어야 하므로, 판정을 집약한 `showsWindowButtons` 로 가린다. */
    assert!(
        APP_VUE.contains("<WindowButtons v-if=\"showsWindowButtons\">"),
        "화면이 창 단추를 `showsWindowButtons` 로 가리지 않습니다"
    );
    assert!(
        !APP_VUE.contains("v-if=\"IS_DESKTOP\""),
        "화면이 「데스크톱인가」를 직접 판정합니다 — 맥에서도 단추가 묘사됩니다"
    );
}

/// 창틀 경계가 호출하는 창의 작업마다, 그것을 개방하는 권한의 명칭.
///
/// **권한이 부재하면 단추가 오류도 없이 아무 작업도 수행하지 않는다.** 그것을 발견하는
/// 수단이 굽는 것 말고는 부재하므로 글자로 대조한다.
const WINDOW_DOORS: &[(&str, &str)] = &[
    ("win.minimize()", "core:window:allow-minimize"),
    ("win.toggleMaximize()", "core:window:allow-toggle-maximize"),
    ("win.close()", "core:window:allow-close"),
];

#[test]
fn every_window_door_has_the_permission_that_opens_it() {
    for (call, permission) in WINDOW_DOORS {
        assert!(
            SHELL_TAURI.contains(call),
            "창틀 경계가 `{call}` 를 호출하지 않습니다 — 검사가 실명한 것입니다"
        );
        assert!(
            CAPABILITIES.contains(permission),
            "`{call}` 를 개방하는 권한 `{permission}` 이 capabilities 에 부재합니다 — \
             단추가 오류도 없이 아무 작업도 수행하지 않습니다"
        );
    }
}

/// **창을 끌 수 있는가.** 제목 표시줄을 걷으면 창을 이동할 길이 끌기 영역뿐이고,
/// 그것은 `core:window:allow-start-dragging` 이 개방한다. 셋이 함께여야 성립한다 —
/// 하나가 누락되면 창이 이동하지 않는데 오류는 발생하지 않는다.
#[test]
fn the_window_can_still_be_dragged_after_the_title_bar_went() {
    assert!(
        TAURI_CONF.contains("\"decorations\": false"),
        "제목 표시줄을 걷지 않았습니다"
    );
    assert!(
        APP_VUE.contains("data-tauri-drag-region"),
        "끌기 영역이 부재합니다 — 창을 이동할 길이 소멸합니다"
    );
    assert!(
        CAPABILITIES.contains("core:window:allow-start-dragging"),
        "끌기를 개방하는 권한이 capabilities 에 부재합니다 — 끌기 영역이 작동하지 않습니다"
    );
}

/// **끌기 영역을 누르는 요소에 부착하지 않았는가.** 부착하면 누르는 즉시 창이 끌려 그 요소가
/// 눌리지 않는다 — 단추가 「반응하지 않는다」로 발현되고 오류는 부재한다.
#[test]
fn the_drag_region_is_not_on_anything_you_press() {
    let mut offenders = Vec::new();
    for (at, _) in APP_VUE.match_indices("data-tauri-drag-region") {
        /* 그 속성이 속한 여는 꼬리표의 명칭을 뒤로 탐색한다. */
        let Some(open) = APP_VUE[..at].rfind('<') else { continue };
        let tag: String = APP_VUE[open + 1..]
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '-')
            .collect();
        if ["button", "a", "input", "select", "textarea"].contains(&tag.as_str()) {
            offenders.push(tag);
        }
    }
    assert!(
        offenders.is_empty(),
        "누르는 요소에 끌기 영역이 부착되었습니다: {offenders:?} — 그 요소가 눌리지 않습니다"
    );
}

/* ── 맥의 창 설정 ──────────────────────────────────────────────────
   맥은 운영체제의 신호등 단추를 존치하므로 제목 표시줄을 걷지 않는다. 그 차이를 플랫폼
   설정 파일이 기재한다.

   **그 파일은 창 설정을 통째로 치환한다.** tauri 의 병합은 RFC 7396 이고 배열은 키별로
   합쳐지지 않는다 — `app.windows` 도 배열이라 플랫폼 항목이 기본 항목을 **대체**하고,
   기재하지 않은 항목은 기본값으로 하강한다. 그래서 창 설정의 정본이 두 곳이 된다.

   한쪽만 수정하는 날 **맥의 창만 제목이나 크기가 상이하게 개방되는데**, 굽기도 검사도
   그것을 인지하지 못한다. 그래서 글자로 대조한다. */

const TAURI_MACOS_CONF: &str = include_str!("../../tauri/tauri.macos.conf.json");

/// **일부러 갈라 둔 열쇠.** 여기 기재하는 행위가 「이 열쇠는 맥에서 상이한 것이 의도다」라는
/// 진술이다 — **뜻을 기재하는 곳이지 빠져나가는 곳이 아니다.** 갈라야 할 사유가 없는 열쇠를
/// 여기 추가하면 그 시점부터 양측이 조용히 분기한다.
///
/// - `decorations` — 맥은 참이다. 신호등을 존치해야 하고, `titleBarStyle: "Overlay"` 가
///   그것을 요구한다.
/// - `titleBarStyle`·`hiddenTitle` — 맥 전용 열쇠라 기본 설정에 부재한다.
const MACOS_MAY_DIFFER: &[&str] = &["decorations", "titleBarStyle", "hiddenTitle"];

/// `app.windows[0]` 을 읽는다.
fn window_conf(src: &str) -> serde_json::Map<String, serde_json::Value> {
    let v: serde_json::Value = serde_json::from_str(src).expect("창 설정을 판독하지 못했습니다");
    v["app"]["windows"][0]
        .as_object()
        .expect("`app.windows[0]` 이 부재합니다")
        .clone()
}

#[test]
fn the_two_window_configs_are_there_to_look_at() {
    assert!(
        !window_conf(TAURI_CONF).is_empty() && !window_conf(TAURI_MACOS_CONF).is_empty(),
        "창 설정을 탐색하지 못했습니다 — 검사가 실명한 것입니다"
    );
}

/// **맥의 창 설정이 기본과 일부러 갈라 둔 열쇠에서만 상이한가.**
#[test]
fn the_macos_window_repeats_everything_it_is_not_meant_to_change() {
    let base = window_conf(TAURI_CONF);
    let mac = window_conf(TAURI_MACOS_CONF);
    let mut drifted = Vec::new();
    /* 기본에 소재하는 열쇠가 맥에서 누락되면 **기본값으로 하강한다** — 그것도 분기다. */
    for (key, want) in &base {
        if MACOS_MAY_DIFFER.contains(&key.as_str()) {
            continue;
        }
        match mac.get(key) {
            None => drifted.push(format!("`{key}` 가 맥 설정에 부재합니다(기본값으로 하강합니다)")),
            Some(got) if got != want => {
                drifted.push(format!("`{key}` 가 상이합니다: 기본 {want} · 맥 {got}"))
            }
            Some(_) => {}
        }
    }
    /* 맥에만 소재하는 열쇠는 백지 목록에 기재되어 있어야 한다. */
    for key in mac.keys() {
        if !base.contains_key(key) && !MACOS_MAY_DIFFER.contains(&key.as_str()) {
            drifted.push(format!("`{key}` 가 맥에만 소재하는데 백지 목록에 부재합니다"));
        }
    }
    assert!(
        drifted.is_empty(),
        "맥의 창 설정이 기본과 분기했습니다: {drifted:?}"
    );
}

/// **맥은 제목 표시줄을 걷지 않는다.** 걷으면 신호등이 소멸하는데 우리 단추는 그려지지
/// 않으므로(`nativeTitleBar` 가 거짓이 되어야 그린다) **창을 닫을 길이 전부 소멸한다.**
#[test]
fn the_mac_keeps_the_buttons_the_system_draws() {
    let mac = window_conf(TAURI_MACOS_CONF);
    assert_eq!(mac.get("decorations"), Some(&serde_json::Value::Bool(true)));
    assert_eq!(
        mac.get("titleBarStyle").and_then(|v| v.as_str()),
        Some("Overlay"),
        "신호등 위에 우리 머리를 겹치려면 `Overlay` 여야 합니다"
    );
    /* 화면이 그 자리를 비우는지. 비우지 않으면 신호등과 글자가 포개진다. */
    assert!(
        APP_VUE.contains("reservesTrafficLights"),
        "맥에서 신호등이 앉을 자리를 비우지 않습니다"
    );
}

/// **두 번 눌러 최대화를 기재했는가.**
///
/// tauri 가 수행해 주지 않는다 — 그 쪽 문서는 그것을 손으로 기재하는 예시로만 제시하고,
/// `data-tauri-drag-region` 이 그것을 수행한다는 진술은 부재한다. 기재한 것이 소멸하는 것은
/// 조용하므로 결속을 본다.
#[test]
fn double_clicking_the_title_bar_is_something_we_wrote_ourselves() {
    assert!(
        WINDOW_FRAME_TS.contains("ev.detail !== 2"),
        "두 번 누름의 판정이 부재합니다"
    );
    assert!(
        APP_VUE.contains("@click=\"onTitleBarDoubleClick\""),
        "창 머리가 두 번 누름을 결속하지 않습니다"
    );
}

const WINDOW_FRAME_TS: &str =
    include_str!("../../../packages/sheetsift-ui/src/composables/useWindowFrame.ts");

/// 그 검사들이 실제로 차단하는지 판정한다. **수호 대상을 탐색하지 못하면 통과가 아니라
/// 실패**이므로, 훼손한 입력으로 정지하는지를 여기에서 함께 본다.
#[test]
fn the_window_frame_checks_catch_what_they_are_there_for() {
    /* 반출이 갈린 상태. */
    let doctored = "export const IS_DESKTOP: boolean = false;\nexport function onlyWeb(): void {}\n";
    assert!(exported(doctored) != exported(SHELL_TAURI));
    /* 끌기 영역이 단추에 부착된 상태를 탐지하는가. */
    let bad = "<button type=\"button\" data-tauri-drag-region>x</button>";
    let mut offenders = Vec::new();
    for (at, _) in bad.match_indices("data-tauri-drag-region") {
        let open = bad[..at].rfind('<').unwrap();
        let tag: String = bad[open + 1..]
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '-')
            .collect();
        if ["button", "a", "input", "select", "textarea"].contains(&tag.as_str()) {
            offenders.push(tag);
        }
    }
    assert_eq!(offenders, ["button"]);
    /* 권한이 누락된 capabilities 를 탐지하는가. */
    let thin = "{ \"permissions\": [\"core:default\"] }";
    assert!(WINDOW_DOORS.iter().any(|(_, p)| !thin.contains(p)));
    /* 맥의 창 설정이 조용히 분기한 상태를 탐지하는가 — 폭만 상이한 벌을 투입한다. */
    let doctored = r#"{"app":{"windows":[{"label":"main","width":1,"decorations":true}]}}"#;
    let base = window_conf(TAURI_CONF);
    let mac = window_conf(doctored);
    let drifted: Vec<&String> = base
        .keys()
        .filter(|k| !MACOS_MAY_DIFFER.contains(&k.as_str()))
        .filter(|k| mac.get(*k) != base.get(*k))
        .collect();
    assert!(
        !drifted.is_empty(),
        "분기한 맥 설정을 탐지하지 못했습니다 — 검사가 실명한 것입니다"
    );
}

/* ── 문서의 제목과 설명 ─────────────────────────────────────────── */

const INDEX_HTML: &str = include_str!("../../../web/index.html");
const APP_TS: &str = include_str!("../../../web/src/lib/app.ts");

/// 쌍으로 감싼 값 하나를 추출한다.
fn between<'a>(src: &'a str, open: &str, close: &str) -> Option<&'a str> {
    let at = src.find(open)? + open.len();
    let rest = &src[at..];
    Some(&rest[..rest.find(close)?])
}

/// 화면이 자신을 호칭하는 명칭(`APP_NAME`).
fn app_name(src: &str) -> Option<&str> {
    between(src, "export const APP_NAME = \"", "\"")
}

/// **탭의 제목이 화면의 명칭과 분기하지 않는가.**
///
/// 제목은 `index.html` 에 기재한다 — 탐색기와 공유 카드는 기동 이전의 문서를
/// 판독하므로 켠 뒤에 부여하면 공백으로 수집된다. 그 대신 명칭이 두 곳에
/// 존재하게 되고, `APP_NAME` 만 변경하면 헤더와 탭이 상이한 명칭을 묘사하는데
/// **어디에서도 오류가 발생하지 않는다.**
#[test]
fn the_tab_title_carries_the_name_the_screen_uses() {
    let name = app_name(APP_TS).expect("APP_NAME 을 탐색하지 못했습니다 — 검사가 실명한 것입니다");
    let title = between(INDEX_HTML, "<title>", "</title>")
        .expect("<title> 을 탐색하지 못했습니다 — 검사가 실명한 것입니다");
    assert!(title.contains(name), "탭의 제목 '{title}' 에 화면의 명칭 '{name}' 이 부재합니다");
}

/// 설명이 부재하면 공유 카드와 탐색 결과가 공백이다. 화면은 정상적으로
/// 묘사되므로 실행하는 시험으로는 발견하지 못한다.
#[test]
fn the_document_states_what_this_is() {
    let meta = between(INDEX_HTML, "name=\"description\"", "/>")
        .expect("설명을 탐색하지 못했습니다 — 검사가 실명한 것입니다");
    let text = between(meta, "content=\"", "\"").unwrap_or("").trim();
    assert!(text.len() > 40, "설명이 지나치게 단축되었습니다: '{text}'");
}

/// 그 검사들이 실제로 차단하는지 판정한다.
#[test]
fn the_check_catches_a_title_that_lost_the_name() {
    assert_eq!(app_name("export const APP_NAME = \"Other\";\n"), Some("Other"));
    let doctored = "<title>Something else</title>";
    let title = between(doctored, "<title>", "</title>").expect("훼손한 입력의 제목");
    assert!(!title.contains("SheetSift"));
    assert!(between(doctored, "name=\"description\"", "/>").is_none());
}
