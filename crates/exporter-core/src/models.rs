//! Catalog of official Google AI Studio / Gemini / Gemma / LearnLM / Imagen / Veo
//! model identifiers mapped to human-readable display names, plus a deterministic
//! fallback formatter for unknown or future model IDs.

/// Strips an optional `models/` prefix and surrounding whitespace.
pub fn normalize_model_id(raw: &str) -> &str {
    let trimmed = raw.trim();
    trimmed.strip_prefix("models/").unwrap_or(trimmed).trim()
}

/// Returns the official display name for a known Google AI Studio model ID,
/// or deterministically formats unknown/future model IDs (e.g. `gemini-4-argon` -> `Gemini 4 Argon`,
/// `gemini-2.5-flash-lite` -> `Gemini 2.5 Flash-Lite`).
pub fn display_name_for_model(raw: &str) -> String {
    let cleaned = normalize_model_id(raw);
    if cleaned.is_empty() {
        return String::new();
    }

    let lower = cleaned.to_ascii_lowercase();
    if let Some(exact) = exact_catalog_match(lower.as_str()) {
        return exact.to_string();
    }

    format_fallback_model_name(cleaned)
}

fn exact_catalog_match(id: &str) -> Option<&'static str> {
    match id {
        // --- Gemini 4 family ---
        "gemini-4-argon" => Some("Gemini 4 Argon"),
        "gemini-4-argon-preview" => Some("Gemini 4 Argon Preview"),
        "gemini-4-hydrogen" => Some("Gemini 4 Hydrogen"),
        "gemini-4-hydrogen-preview" => Some("Gemini 4 Hydrogen Preview"),
        "gemini-4-neon" => Some("Gemini 4 Neon"),
        "gemini-4-neon-preview" => Some("Gemini 4 Neon Preview"),
        "gemini-4-carbon" => Some("Gemini 4 Carbon"),
        "gemini-4-carbon-preview" => Some("Gemini 4 Carbon Preview"),
        "gemini-4-pro" => Some("Gemini 4 Pro"),
        "gemini-4-pro-preview" => Some("Gemini 4 Pro Preview"),
        "gemini-4-flash" => Some("Gemini 4 Flash"),
        "gemini-4-flash-preview" => Some("Gemini 4 Flash Preview"),
        "gemini-4-flash-lite" => Some("Gemini 4 Flash-Lite"),
        "gemini-4-flash-lite-preview" => Some("Gemini 4 Flash-Lite Preview"),
        "gemini-4.0-pro" => Some("Gemini 4.0 Pro"),
        "gemini-4.0-flash" => Some("Gemini 4.0 Flash"),
        "gemini-4.0-flash-lite" => Some("Gemini 4.0 Flash-Lite"),

        // --- Gemini 3 / 3.1 family ---
        "gemini-3-pro" => Some("Gemini 3 Pro"),
        "gemini-3-pro-preview" => Some("Gemini 3 Pro Preview"),
        "gemini-3-pro-image-preview" => Some("Gemini 3 Pro Image Preview"),
        "gemini-3-flash" => Some("Gemini 3 Flash"),
        "gemini-3-flash-preview" => Some("Gemini 3 Flash Preview"),
        "gemini-3-flash-lite" => Some("Gemini 3 Flash-Lite"),
        "gemini-3-flash-lite-preview" => Some("Gemini 3 Flash-Lite Preview"),
        "gemini-3.1-pro" => Some("Gemini 3.1 Pro"),
        "gemini-3.1-pro-preview" => Some("Gemini 3.1 Pro Preview"),
        "gemini-3.1-flash" => Some("Gemini 3.1 Flash"),
        "gemini-3.1-flash-preview" => Some("Gemini 3.1 Flash Preview"),
        "gemini-3.1-flash-lite" => Some("Gemini 3.1 Flash-Lite"),
        "gemini-3.1-flash-lite-preview" => Some("Gemini 3.1 Flash-Lite Preview"),
        "gemini-3.1-flash-image-preview" => Some("Gemini 3.1 Flash Image Preview"),

        // --- Gemini 2.5 family ---
        "gemini-2.5-pro" => Some("Gemini 2.5 Pro"),
        "gemini-2.5-pro-preview" => Some("Gemini 2.5 Pro Preview"),
        "gemini-2.5-pro-exp-03-25" => Some("Gemini 2.5 Pro Experimental 03-25"),
        "gemini-2.5-pro-preview-03-25" => Some("Gemini 2.5 Pro Preview 03-25"),
        "gemini-2.5-pro-preview-05-06" => Some("Gemini 2.5 Pro Preview 05-06"),
        "gemini-2.5-pro-preview-06-05" => Some("Gemini 2.5 Pro Preview 06-05"),
        "gemini-2.5-pro-preview-tts" => Some("Gemini 2.5 Pro Preview TTS"),
        "gemini-2.5-flash" => Some("Gemini 2.5 Flash"),
        "gemini-2.5-flash-preview" => Some("Gemini 2.5 Flash Preview"),
        "gemini-2.5-flash-preview-04-17" => Some("Gemini 2.5 Flash Preview 04-17"),
        "gemini-2.5-flash-preview-05-20" => Some("Gemini 2.5 Flash Preview 05-20"),
        "gemini-2.5-flash-preview-09-2025" => Some("Gemini 2.5 Flash Preview 09-2025"),
        "gemini-2.5-flash-preview-tts" => Some("Gemini 2.5 Flash Preview TTS"),
        "gemini-2.5-flash-image" => Some("Gemini 2.5 Flash Image"),
        "gemini-2.5-flash-image-preview" => Some("Gemini 2.5 Flash Image Preview"),
        "gemini-2.5-flash-native-audio-dialog" => Some("Gemini 2.5 Flash Native Audio Dialog"),
        "gemini-2.5-flash-preview-native-audio-dialog" => {
            Some("Gemini 2.5 Flash Preview Native Audio Dialog")
        }
        "gemini-2.5-flash-lite" => Some("Gemini 2.5 Flash-Lite"),
        "gemini-2.5-flash-lite-preview" => Some("Gemini 2.5 Flash-Lite Preview"),
        "gemini-2.5-flash-lite-preview-06-17" => Some("Gemini 2.5 Flash-Lite Preview 06-17"),
        "gemini-2.5-flash-lite-preview-09-2025" => Some("Gemini 2.5 Flash-Lite Preview 09-2025"),

        // --- Gemini 2.0 family ---
        "gemini-2.0-flash" => Some("Gemini 2.0 Flash"),
        "gemini-2.0-flash-001" => Some("Gemini 2.0 Flash 001"),
        "gemini-2.0-flash-exp" => Some("Gemini 2.0 Flash Experimental"),
        "gemini-2.0-flash-exp-image-generation" => {
            Some("Gemini 2.0 Flash Image Generation Experimental")
        }
        "gemini-2.0-flash-lite" => Some("Gemini 2.0 Flash-Lite"),
        "gemini-2.0-flash-lite-001" => Some("Gemini 2.0 Flash-Lite 001"),
        "gemini-2.0-flash-lite-preview" => Some("Gemini 2.0 Flash-Lite Preview"),
        "gemini-2.0-flash-lite-preview-02-05" => Some("Gemini 2.0 Flash-Lite Preview 02-05"),
        "gemini-2.0-flash-thinking-exp" => Some("Gemini 2.0 Flash Thinking Experimental"),
        "gemini-2.0-flash-thinking-exp-1219" => Some("Gemini 2.0 Flash Thinking Experimental 1219"),
        "gemini-2.0-flash-thinking-exp-01-21" => {
            Some("Gemini 2.0 Flash Thinking Experimental 01-21")
        }
        "gemini-2.0-pro-exp" => Some("Gemini 2.0 Pro Experimental"),
        "gemini-2.0-pro-exp-02-05" => Some("Gemini 2.0 Pro Experimental 02-05"),
        "gemini-2.0-flash-live-001" => Some("Gemini 2.0 Flash Live 001"),

        // --- Gemini 1.5 / 1.0 & Experimental family ---
        "gemini-1.5-pro" => Some("Gemini 1.5 Pro"),
        "gemini-1.5-pro-001" => Some("Gemini 1.5 Pro 001"),
        "gemini-1.5-pro-002" => Some("Gemini 1.5 Pro 002"),
        "gemini-1.5-pro-latest" => Some("Gemini 1.5 Pro Latest"),
        "gemini-1.5-pro-exp-0801" => Some("Gemini 1.5 Pro Experimental 0801"),
        "gemini-1.5-pro-exp-0827" => Some("Gemini 1.5 Pro Experimental 0827"),
        "gemini-1.5-flash" => Some("Gemini 1.5 Flash"),
        "gemini-1.5-flash-001" => Some("Gemini 1.5 Flash 001"),
        "gemini-1.5-flash-002" => Some("Gemini 1.5 Flash 002"),
        "gemini-1.5-flash-latest" => Some("Gemini 1.5 Flash Latest"),
        "gemini-1.5-flash-exp-0827" => Some("Gemini 1.5 Flash Experimental 0827"),
        "gemini-1.5-flash-8b" => Some("Gemini 1.5 Flash-8B"),
        "gemini-1.5-flash-8b-001" => Some("Gemini 1.5 Flash-8B 001"),
        "gemini-1.5-flash-8b-latest" => Some("Gemini 1.5 Flash-8B Latest"),
        "gemini-1.5-flash-8b-exp-0827" => Some("Gemini 1.5 Flash-8B Experimental 0827"),
        "gemini-1.5-flash-8b-exp-0924" => Some("Gemini 1.5 Flash-8B Experimental 0924"),
        "gemini-1.0-pro" => Some("Gemini 1.0 Pro"),
        "gemini-1.0-pro-001" => Some("Gemini 1.0 Pro 001"),
        "gemini-1.0-pro-latest" => Some("Gemini 1.0 Pro Latest"),
        "gemini-1.0-pro-vision-latest" => Some("Gemini 1.0 Pro Vision Latest"),
        "gemini-pro" => Some("Gemini Pro"),
        "gemini-pro-vision" => Some("Gemini Pro Vision"),
        "gemini-ultra" => Some("Gemini Ultra"),
        "gemini-exp-1114" => Some("Gemini Experimental 1114"),
        "gemini-exp-1121" => Some("Gemini Experimental 1121"),
        "gemini-exp-1206" => Some("Gemini Experimental 1206"),
        "gemini-flash-latest" => Some("Gemini Flash Latest"),
        "gemini-flash-lite-latest" => Some("Gemini Flash-Lite Latest"),
        "gemini-pro-latest" => Some("Gemini Pro Latest"),

        // --- Gemma 2 / 3 / 3n ---
        "gemma-2-2b-it" => Some("Gemma 2 2B IT"),
        "gemma-2-9b-it" => Some("Gemma 2 9B IT"),
        "gemma-2-27b-it" => Some("Gemma 2 27B IT"),
        "gemma-3-1b-it" => Some("Gemma 3 1B IT"),
        "gemma-3-4b-it" => Some("Gemma 3 4B IT"),
        "gemma-3-12b-it" => Some("Gemma 3 12B IT"),
        "gemma-3-27b-it" => Some("Gemma 3 27B IT"),
        "gemma-3n-e2b-it" => Some("Gemma 3n E2B IT"),
        "gemma-3n-e4b-it" => Some("Gemma 3n E4B IT"),

        // --- LearnLM ---
        "learnlm-1.5-pro-experimental" => Some("LearnLM 1.5 Pro Experimental"),
        "learnlm-2.0-flash-experimental" => Some("LearnLM 2.0 Flash Experimental"),

        // --- Imagen 3 / 4 ---
        "imagen-3.0-generate-001" => Some("Imagen 3.0"),
        "imagen-3.0-generate-002" => Some("Imagen 3.0 (002)"),
        "imagen-3.0-fast-generate-001" => Some("Imagen 3.0 Fast"),
        "imagen-4.0-generate-001" => Some("Imagen 4.0"),
        "imagen-4.0-fast-generate-001" => Some("Imagen 4.0 Fast"),
        "imagen-4.0-ultra-generate-001" => Some("Imagen 4.0 Ultra"),
        "imagen-4.0-generate-preview-06-06" => Some("Imagen 4.0 Preview 06-06"),
        "imagen-4.0-ultra-generate-preview-06-06" => Some("Imagen 4.0 Ultra Preview 06-06"),

        // --- Veo 2 / 3 ---
        "veo-2.0-generate-001" => Some("Veo 2.0"),
        "veo-3.0-generate-001" => Some("Veo 3.0"),
        "veo-3.0-fast-generate-001" => Some("Veo 3.0 Fast"),
        "veo-3.0-generate-preview" => Some("Veo 3.0 Preview"),

        _ => None,
    }
}

fn format_fallback_model_name(cleaned: &str) -> String {
    let raw_parts: Vec<&str> = cleaned.split('-').filter(|p| !p.is_empty()).collect();
    if raw_parts.is_empty() {
        return cleaned.to_string();
    }

    let mut out: Vec<String> = Vec::with_capacity(raw_parts.len());
    let mut i = 0usize;
    while i < raw_parts.len() {
        let part = raw_parts[i];
        let lower = part.to_ascii_lowercase();

        // Merge compound `flash-lite` -> `Flash-Lite`
        if lower == "flash"
            && i + 1 < raw_parts.len()
            && raw_parts[i + 1].eq_ignore_ascii_case("lite")
        {
            out.push("Flash-Lite".to_string());
            i += 2;
            continue;
        }

        // Preserve date pairs like `03-25` or `09-2025` with a hyphen
        if is_two_digit_num(part)
            && i + 1 < raw_parts.len()
            && (is_two_digit_num(raw_parts[i + 1]) || is_four_digit_year(raw_parts[i + 1]))
        {
            out.push(format!("{}-{}", part, raw_parts[i + 1]));
            i += 2;
            continue;
        }

        out.push(format_single_token(part, &lower));
        i += 1;
    }

    out.join(" ")
}

fn is_two_digit_num(s: &str) -> bool {
    s.len() == 2 && s.bytes().all(|b| b.is_ascii_digit())
}

fn is_four_digit_year(s: &str) -> bool {
    s.len() == 4 && s.bytes().all(|b| b.is_ascii_digit())
}

fn is_param_size_token(lower: &str) -> bool {
    let body = lower.strip_prefix('e').unwrap_or(lower);
    if let Some(num) = body.strip_suffix('b') {
        !num.is_empty() && num.bytes().all(|b| b.is_ascii_digit() || b == b'.')
    } else {
        false
    }
}

fn format_single_token(orig: &str, lower: &str) -> String {
    // Preserve numeric/version tokens like `2.5`, `3.1`, `001`, `3n`
    if orig.bytes().all(|b| b.is_ascii_digit() || b == b'.') {
        return orig.to_string();
    }
    if orig.len() >= 2
        && orig.as_bytes()[0].is_ascii_digit()
        && orig[1..].bytes().all(|b| b.is_ascii_alphanumeric() || b == b'.')
        && !is_param_size_token(lower)
    {
        return lower.to_string();
    }

    match lower {
        "learnlm" => "LearnLM".to_string(),
        "tts" => "TTS".to_string(),
        "it" => "IT".to_string(),
        "exp" => "Exp".to_string(),
        "preview" => "Preview".to_string(),
        "lite" => "Lite".to_string(),
        "pro" => "Pro".to_string(),
        "flash" => "Flash".to_string(),
        "ultra" => "Ultra".to_string(),
        "nano" => "Nano".to_string(),
        "mini" => "Mini".to_string(),
        "qa" => "QA".to_string(),
        "aqa" => "AQA".to_string(),
        _ if is_param_size_token(lower) => lower.to_ascii_uppercase(),
        _ => {
            let mut chars = lower.chars();
            match chars.next() {
                None => String::new(),
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
            }
        }
    }
}
