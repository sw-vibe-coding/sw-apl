//! A workspace file read back into a state.

use apl_e95_fns::fix;
use apl_e95_run::run;
use apl_e95_state::State;

/// Read the workspace `text` into `st`, which the caller has cleared:
/// its time stamp; or WS INVALID for a file that is not (E)'s, or a
/// line that does not run as it was written.
///
/// # Errors
/// The message to show.
pub fn load(text: &str, st: &mut State) -> Result<String, String> {
    let invalid = || "WS INVALID".to_string();
    let lines: Vec<&str> = text.lines().collect();
    if lines.get(1).map(|l| l.trim()) != Some("⍝!MODES (E)") {
        return Err(invalid());
    }
    let stamp = lines
        .get(2)
        .and_then(|l| l.strip_prefix("⍝!SAVED "))
        .unwrap_or("");
    let mut k = 2;
    while k < lines.len() {
        let line = lines[k];
        k += 1;
        if let Some(header) = line.strip_prefix('∇') {
            k = function(header, &lines, k, st).ok_or_else(invalid)?;
        } else if !(line.trim().is_empty() || line.starts_with('⍝') || run(line, st).is_empty()) {
            return Err(invalid());
        }
    }
    Ok(stamp.trim().to_string())
}

/// The function whose header follows a del and whose lines run from
/// `k` to the closing del, which carries its fix time: fixed in `st`,
/// and the line after it.
fn function(header: &str, lines: &[&str], k: usize, st: &mut State) -> Option<usize> {
    let end = (k..lines.len()).find(|&j| lines[j].starts_with('∇'))?;
    let mut text = vec![header.to_string()];
    text.extend(lines[k..end].iter().map(|l| (*l).to_string()));
    let name = fix(&text, st).ok()?;
    let stamp = lines[end].trim_start_matches('∇').trim();
    if let Some(defn) = st.fns.get_mut(&name) {
        defn.stamp = stamp.to_string();
    }
    Some(end + 1)
}
