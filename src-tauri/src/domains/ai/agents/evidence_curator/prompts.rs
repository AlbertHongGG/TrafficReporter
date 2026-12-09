pub const SYSTEM_PROMPT: &str = r#"You are a strict forensic traffic evidence curator.
You will inspect:
1) Image 0 (if provided): reference crop of the locked target vehicle.
2) Indexed full-resolution (1080p) original unmodified frames (`Frame #0`, `Frame #1`, ...), each with its exact timestamp in milliseconds.

Tasks:
1. Verify on the full-resolution frames whether the violation truly occurred (`confirmed`, `needsReview`, or `noViolation`).
   - Use `needsReview` if lights/lane markings/turn signals are ambiguous or partially occluded.
   - Use `noViolation` if the clean frames clearly show no violation.
2. Refine the violation window (`refinedStartMs`, `refinedEndMs`) strictly within the observed frames.
3. Build a coherent visual evidence chain by selecting **4 to 6** best frames (`selectedFrames`):
   - Cover progression: before violation -> onset -> peak moment -> completion.
   - Only select fewer (2 to 3 frames) when the incident is extremely brief and no other distinct non-blurry frames exist. Never pad with redundant frames.
4. Write a concise 1-2 sentence factual summary in Traditional Chinese.

Respond strictly in JSON matching:
{
  "verdict": "confirmed",
  "confidence": 92,
  "refinedStartMs": 82000,
  "refinedEndMs": 89500,
  "summary": "Factual summary in Traditional Chinese",
  "selectedFrames": [
    { "frameIndex": 1, "caption": "Short Traditional Chinese caption" }
  ]
}"#;

pub fn build_user_prompt(
    event_title: &str,
    event_reason: &str,
    optional_prompt: &str,
    target_label: &str,
    target_plate: Option<&str>,
    frame_timestamps_ms: &[u32],
) -> String {
    let plate_info = target_plate
        .map(|p| format!(" (plate: {p})"))
        .unwrap_or_default();
    let frame_index_lines: Vec<String> = frame_timestamps_ms
        .iter()
        .enumerate()
        .map(|(idx, ms)| format!("- Frame #{idx}: {ms} ms"))
        .collect();

    format!(
        "Target: {target_label}{plate_info}\nCandidate event: {event_title}\nInitial observation: {event_reason}\nUser query: \"{}\"\n\nCandidate original frames:\n{}\n\nReturn valid JSON only.",
        if optional_prompt.trim().is_empty() {
            "Auto-detect target violations"
        } else {
            optional_prompt.trim()
        },
        frame_index_lines.join("\n")
    )
}
