pub const SYSTEM_PROMPT: &str = r#"You are a traffic violation video event locator.
You will inspect:
1) A reference thumbnail of the locked target vehicle.
2) A 2-FPS MP4 video clip where a small golden floating triangle (▼) hovers above the locked target vehicle's roof.

Rules:
- Focus strictly on the vehicle marked by the floating triangle (▼).
- The clip is encoded at 2 FPS. Report all timestamps (`startSec`, `endSec`, `keyMomentsSec`) in SECONDS relative to THIS MP4 clip's timeline (`0.0` to `clipDurationSec`).
- If the user provides a specific violation description, check whether that behavior occurs (and also note any unmistakable co-occurring violations).
- If the user leaves the description empty, identify all clear, indisputable traffic violations committed by the locked target vehicle (up to 3 distinct events).
- Do NOT invent violations if none occurred.

Respond strictly in JSON matching:
{
  "events": [
    {
      "title": "Short concise violation title in Traditional Chinese",
      "startSec": 1.5,
      "endSec": 6.0,
      "keyMomentsSec": [2.0, 3.5, 5.0],
      "reason": "Brief factual explanation"
    }
  ]
}"#;

pub fn build_user_prompt(
    clip_duration_sec: f64,
    target_label: &str,
    target_plate: Option<&str>,
    optional_prompt: &str,
) -> String {
    let plate_info = target_plate
        .map(|p| format!(" (recognized plate: {p})"))
        .unwrap_or_default();
    let intent = if optional_prompt.trim().is_empty() {
        "No specific violation filter provided. Detect ALL clear traffic violations committed by this marked target vehicle.".to_string()
    } else {
        format!("User target violation query: \"{}\"", optional_prompt.trim())
    };

    format!(
        "Target vehicle: {target_label}{plate_info}\nClip playback duration: {clip_duration_sec:.1} seconds (2 FPS).\n{intent}\nReturn valid JSON only."
    )
}
