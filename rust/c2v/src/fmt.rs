//! Cross-language-stable numeric and string formatting (spec §3.2.1, §6.3).
//! The library ships its own round-half-to-even fixed-point formatter so that
//! JVM / JS / Native `Double.toString` differences cannot change bytes.

/// Round `x` to `digits` fraction digits, half-to-even, fixed-point (no exponent).
/// `-0.0` normalizes to `0.0`. Caller guarantees `x` is finite.
pub fn fmt_fixed(x: f64, digits: u32) -> String {
    let scale = 10f64.powi(digits as i32);
    let scaled = x * scale;
    let neg = scaled.is_sign_negative();
    let a = scaled.abs();
    // round half to even on the (already IEEE-rounded) scaled magnitude
    let floor = a.floor();
    let frac = a - floor;
    let rounded = if frac < 0.5 {
        floor
    } else if frac > 0.5 {
        floor + 1.0
    } else {
        // exact tie -> to even
        if (floor as i64) % 2 == 0 { floor } else { floor + 1.0 }
    };
    let mut int_part = rounded as i128; // magnitude in units of 10^-digits
    let sign = if neg && int_part != 0 { "-" } else { "" };
    if digits == 0 {
        return format!("{sign}{int_part}");
    }
    let d = digits as usize;
    // split into whole and fractional decimal digits
    let divisor = 10i128.pow(digits);
    let whole = int_part / divisor;
    let frac_part = (int_part % divisor).unsigned_abs();
    int_part = whole; // reuse unused warning avoidance
    let _ = int_part;
    format!("{sign}{whole}.{:0width$}", frac_part, width = d)
}

/// hae per spec: absent / non-finite / >= 9999999 -> "u"; else 1 dp half-even.
pub fn fmt_hae(hae: Option<f64>) -> String {
    match hae {
        Some(v) if v.is_finite() && v < 9_999_999.0 => fmt_fixed(v, 1),
        _ => "u".to_string(),
    }
}

/// Normalize a CTP-1 string value: NFC, trim, collapse internal whitespace runs
/// (incl. tab/newline) to a single U+0020, then escape \\ | = and LF.
pub fn norm_ctp_value(s: &str) -> String {
    use unicode_normalization::UnicodeNormalization;
    let nfc: String = s.nfc().collect();
    let trimmed = nfc.trim();
    // collapse internal whitespace runs
    let mut collapsed = String::with_capacity(trimmed.len());
    let mut in_ws = false;
    for ch in trimmed.chars() {
        if ch.is_whitespace() {
            if !in_ws {
                collapsed.push(' ');
                in_ws = true;
            }
        } else {
            collapsed.push(ch);
            in_ws = false;
        }
    }
    // escape
    let mut out = String::with_capacity(collapsed.len());
    for ch in collapsed.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '|' => out.push_str("\\|"),
            '=' => out.push_str("\\="),
            '\n' => out.push_str("\\n"),
            _ => out.push(ch),
        }
    }
    out
}

/// NFC without the CTP escaping, for general string normalization.
pub fn nfc(s: &str) -> String {
    use unicode_normalization::UnicodeNormalization;
    s.nfc().collect()
}
