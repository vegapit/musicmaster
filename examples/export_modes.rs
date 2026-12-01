//! Prints every root/scale/mode combination (optimised spelling) as JSON on stdout.
//! Usage: cargo run --release --example export_modes > modes.json
use std::collections::BTreeMap;
use std::convert::TryFrom;

use musicmaster::{get_mode_names, Chord, Mode, Note, Scale};
use serde_json::{json, Value};

const SCALES: [&str; 7] = [
    "Major",
    "MelodicMinor",
    "HarmonicMajor",
    "HarmonicMinor",
    "DoubleHarmonic",
    "Diminished",
    "WholeTone",
];

const ROOTS: [&str; 17] = [
    "C", "C#", "Db", "D", "D#", "Eb", "E", "F", "F#", "Gb", "G", "G#", "Ab", "A", "A#", "Bb", "B",
];

fn chord_name(chord: &Option<Chord>) -> String {
    chord.as_ref().map_or_else(|| "?".to_string(), |c| c.to_string())
}

fn analyse(root: &str, scale: &str, degree: usize) -> Result<Value, String> {
    let root_note = Note::try_from(root).map_err(|e| format!("{e}: {root}"))?;
    let scale = Scale::try_from(scale).map_err(|e| format!("{e}: {scale}"))?;
    let mode_name = get_mode_names(&scale)
        .get(degree)
        .copied()
        .ok_or_else(|| format!("Mode degree {degree} out of range"))?;

    let mode = Mode::new(root_note.clone(), scale, degree);
    let notes = mode.get_notes(true);
    let triads = mode.get_chords(true, false);
    let chords = mode.get_chords(true, true);

    let rows: Vec<Value> = notes
        .iter()
        .enumerate()
        .map(|(i, note)| {
            json!({
                "numeral": note.as_numeral(&root_note, i),
                "note": note.to_string(),
                "triad": chord_name(&triads[i]),
                "chord": chord_name(&chords[i]),
            })
        })
        .collect();

    Ok(json!({ "title": format!("{root} {mode_name}"), "rows": rows }))
}

fn main() {
    // Panics are caught and exported as errors; keep stderr quiet.
    std::panic::set_hook(Box::new(|_| {}));

    let mut results = BTreeMap::new();
    let mut scales = serde_json::Map::new();
    let mut errors = 0;
    for scale in SCALES {
        let modes = get_mode_names(&Scale::try_from(scale).expect("known scale"));
        for degree in 0..modes.len() {
            for root in ROOTS {
                let value = std::panic::catch_unwind(|| analyse(root, scale, degree))
                    .unwrap_or_else(|_| Err(format!("Cannot compute {root} {scale} (mode {}).", degree + 1)))
                    .unwrap_or_else(|e| {
                        errors += 1;
                        json!({ "error": e })
                    });
                results.insert(format!("{root}|{scale}|{degree}"), value);
            }
        }
        scales.insert(scale.to_string(), json!(modes));
    }
    eprintln!("{} combinations, {} errors", results.len(), errors);
    println!("{}", json!({ "roots": ROOTS, "scales": scales, "results": results }));
}
