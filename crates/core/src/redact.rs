//! Masks API keys and tokens before anything is logged or shown in an error.
use regex::Regex;
use std::sync::OnceLock;

fn patterns() -> &'static [(Regex, &'static str)] {
    static P: OnceLock<Vec<(Regex, &'static str)>> = OnceLock::new();
    P.get_or_init(|| vec![
        (Regex::new(r"\bsk-[A-Za-z0-9_\-]{8,}").unwrap(), "sk-***"),
        (Regex::new(r"\bAIza[0-9A-Za-z_\-]{20,}").unwrap(), "AIza***"),
        (Regex::new(r"(?i)(bearer\s+)[A-Za-z0-9._\-~+/=]+").unwrap(), "${1}***"),
        (Regex::new(r"(?i)(x-api-key|x-goog-api-key|authorization)(\s*[:=]\s*)[^\s,;]+").unwrap(), "${1}${2}***"),
        (Regex::new(r"(?i)([?&](?:api_?key|key|token|access_token)=)[^&\s]+").unwrap(), "${1}***"),
    ])
}

pub fn redact(s: &str) -> String {
    let mut out = s.to_string();
    for (re, rep) in patterns() { out = re.replace_all(&out, *rep).into_owned(); }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redacts_known_key_shapes() {
        let cases = [
            ("key sk-ant-api03-AbC_dEf-123456789012345 failed", "sk-ant-"),
            ("openai sk-proj-abcdefghijklmnop1234", "sk-proj-abc"),
            ("gemini AIzaSyA1b2C3d4E5f6G7h8I9j0KlMnOpQrStUvW", "AIzaSy"),
            ("Authorization: Bearer abc.def.ghi123", "abc.def"),
            ("x-api-key: secretvalue123", "secretvalue"),
            ("GET https://x.io/q?symbol=NVDA&apikey=ZZZ999&token=TTT111", "ZZZ999"),
        ];
        for (input, leaked) in cases {
            let out = redact(input);
            assert!(!out.contains(leaked), "{input} -> {out}");
            assert!(out.contains("***"), "{out}");
        }
        assert!(redact("?symbol=NVDA&apikey=ZZZ").contains("symbol=NVDA"));
    }

    #[test]
    fn leaves_normal_text() {
        let t = "RSI 61.2 near support at 137.50 (ask-for-help)";
        assert_eq!(redact(t), t);
    }
}
