extern crate musicmaster;

use musicmaster::{Note, NoteLetter, NoteAccidental, Scale, Chord, Mode, ChordQuality, ChordPosition};
use musicmaster::{all_note_letters, all_note_accidentals, get_mode_names};
use std::convert::TryFrom;

#[test]
fn scale_from() {
    let scale = Scale::try_from("HarmonicMajor").unwrap();
    assert_eq!( scale, Scale::HarmonicMajor );
}

#[test]
fn mode_major() {
    let root_note = Note::new( NoteLetter::A, NoteAccidental::Natural);
    let mode = Mode::new(root_note, Scale::Major, 5);
    let triads : Vec<Chord> = mode.get_chords(true, true).into_iter()
        .map(|opt| opt.unwrap())
        .collect();

    assert_eq!(triads[0].to_string(), String::from("Am7"));
    assert_eq!(triads[1].to_string(), String::from("Bm7(b5)"));
    assert_eq!(triads[2].to_string(), String::from("CMaj7"));
    assert_eq!(triads[3].to_string(), String::from("Dm7"));
    assert_eq!(triads[4].to_string(), String::from("Em7"));
    assert_eq!(triads[5].to_string(), String::from("FMaj7"));
    assert_eq!(triads[6].to_string(), String::from("G7"));

    assert_eq!(triads[0].as_numeral(&root_note, 0), String::from("I"));
    assert_eq!(triads[1].as_numeral(&root_note, 1), String::from("II"));
    assert_eq!(triads[2].as_numeral(&root_note, 2), String::from("bIII"));
    assert_eq!(triads[3].as_numeral(&root_note, 3), String::from("IV"));
    assert_eq!(triads[4].as_numeral(&root_note, 4), String::from("V"));
    assert_eq!(triads[5].as_numeral(&root_note, 5), String::from("bVI"));
    assert_eq!(triads[6].as_numeral(&root_note, 6), String::from("bVII"));
}

#[test]
fn mode_notes() {
    let root_note = Note::new( NoteLetter::A, NoteAccidental::Natural );
    let phrygian_mode = Mode::new( root_note, Scale::Major, 2 );
    
    let notes = phrygian_mode.get_notes(true);
    assert_eq!(notes[0].to_string(), String::from("A"));
    assert_eq!(notes[1].to_string(), String::from("Bb"));
    assert_eq!(notes[2].to_string(), String::from("C"));
    assert_eq!(notes[3].to_string(), String::from("D"));
    assert_eq!(notes[4].to_string(), String::from("E"));
    assert_eq!(notes[5].to_string(), String::from("F"));
    assert_eq!(notes[6].to_string(), String::from("G"));

    let intervals = phrygian_mode.get_root_intervals();
    assert_eq!(intervals[0].to_string(), String::from("P1"));
    assert_eq!(intervals[1].to_string(), String::from("m2"));
    assert_eq!(intervals[2].to_string(), String::from("m3"));
    assert_eq!(intervals[3].to_string(), String::from("P4"));
    assert_eq!(intervals[4].to_string(), String::from("P5"));
    assert_eq!(intervals[5].to_string(), String::from("m6"));
    assert_eq!(intervals[6].to_string(), String::from("m7"));
}

#[test]
fn mode_chord_contain() {
    let root_note = Note::new( NoteLetter::C, NoteAccidental::Natural );
    let phrygian_mode = Mode::new(root_note, Scale::Major, 2);
    
    let cminor7 = Chord::new( Note::new( NoteLetter::C, NoteAccidental::Natural), ChordQuality::MinorSeventh, ChordPosition::Root );
    assert_eq!(phrygian_mode.chord_numeral(&cminor7).unwrap(), String::from("I"));

    let fminor7 = Chord::new( Note::new( NoteLetter::F, NoteAccidental::Natural), ChordQuality::MinorSeventh, ChordPosition::Root );
    assert_eq!(phrygian_mode.chord_numeral(&fminor7).unwrap(), String::from("IV"));
}

#[test]
fn all_major_modes() {
    for letter in all_note_letters() {
        for accidental in all_note_accidentals() {
            for degree in 1..8 {
                let root_note = Note::new( letter, accidental );
                let phrygian_mode = Mode::new( root_note, Scale::Major, degree );
                let intervals = phrygian_mode.get_root_intervals();
                assert_eq!(intervals.len(), 7);
                let notes = phrygian_mode.get_notes(false);
                assert_eq!(notes.len(), 7);
            }
        }
    }
}
#[test]
fn get_notes_never_panics() {
    let scales = ["Major","MelodicMinor","HarmonicMajor","HarmonicMinor","DoubleHarmonic","Diminished","WholeTone","Chromatic"];
    for letter in all_note_letters() {
        for accidental in all_note_accidentals() {
            for name in scales.iter() {
                let scale = Scale::try_from(*name).unwrap();
                for degree in 0..get_mode_names(&scale).len() {
                    for optimise in [true, false] {
                        let mode = Mode::new(Note::new(letter, accidental), scale.clone(), degree);
                        let notes = mode.get_notes(optimise);
                        assert_eq!(notes.len(), mode.get_intervals().len() + 1);
                    }
                }
            }
        }
    }
}

#[test]
fn optimised_relaxes_letters_when_no_single_accidental_spelling() {
    let notes = Mode::new(Note::try_from("Gb").unwrap(), Scale::Major, 1).get_notes(true);
    let names : Vec<String> = notes.iter().map(|n| n.to_string()).collect();
    assert_eq!(names, vec!["Gb","Ab","A","B","Db","Eb","Fb"]);
}

fn names(notes: &Vec<Note>) -> Vec<String> {
    notes.iter().map(|n| n.to_string()).collect()
}

fn parse_mode(head: &str) -> Mode {
    let parts : Vec<&str> = head.split(' ').collect();
    Mode::new(Note::try_from(parts[0]).unwrap(), Scale::try_from(parts[1]).unwrap(), parts[2].parse().unwrap())
}

fn all_roots() -> Vec<Note> {
    let mut roots = Vec::new();
    for letter in all_note_letters() {
        for accidental in all_note_accidentals() {
            roots.push( Note::new(letter, accidental) );
        }
    }
    roots
}

fn all_scales() -> Vec<Scale> {
    ["Major","MelodicMinor","HarmonicMajor","HarmonicMinor","DoubleHarmonic","Diminished","WholeTone","Chromatic"].iter()
        .map(|s| Scale::try_from(*s).unwrap())
        .collect()
}

#[test]
fn diminished_optimised_spelling() {
    let c = Note::try_from("C").unwrap();
    let whole_half = Mode::new(c, Scale::Diminished, 0).get_notes(true);
    assert_eq!(names(&whole_half), vec!["C","D","Eb","F","Gb","Ab","A","B"]);
    let half_whole = Mode::new(c, Scale::Diminished, 1).get_notes(true);
    assert_eq!(half_whole.len(), 8);
    assert_eq!(half_whole[7].to_string(), "Bb");
}

#[test]
fn whole_tone_optimised_spelling() {
    let notes = Mode::new(Note::try_from("C").unwrap(), Scale::WholeTone, 0).get_notes(true);
    assert_eq!(names(&notes), vec!["C","D","E","F#","G#","A#"]);
}

#[test]
fn optimised_matches_heptatonic_baseline() {
    let mut checked = 0;
    for line in include_str!("data/optimised_baseline_heptatonic.txt").lines() {
        let (head, expected) = line.split_once(": ").unwrap();
        let (head, kind) = head.rsplit_once(' ').unwrap();
        if kind != "consecutive" { continue; }
        let notes = parse_mode(head).get_notes(true);
        assert_eq!(names(&notes).join(" "), expected, "{}", head);
        checked += 1;
    }
    assert_eq!(checked, 415);
}

#[test]
fn unoptimised_matches_baseline() {
    for line in include_str!("data/unoptimised_baseline.txt").lines() {
        let (head, expected) = line.split_once(": ").unwrap();
        let notes = parse_mode(head).get_notes(false);
        assert_eq!(names(&notes).join(" "), expected, "{}", head);
    }
}

#[test]
fn optimised_keeps_pitches() {
    for root in all_roots() {
        for scale in all_scales() {
            for degree in 0..get_mode_names(&scale).len() {
                let mode = Mode::new(root, scale.clone(), degree);
                let plain = mode.get_notes(false);
                let optimised = mode.get_notes(true);
                assert_eq!(plain.len(), optimised.len());
                for (a, b) in plain.iter().zip(optimised.iter()) {
                    assert_eq!(a.get_index(), b.get_index(), "{} {} {}", root, scale, degree);
                }
                assert_eq!(optimised[0].to_string(), root.to_string());
            }
        }
    }
}

#[test]
fn diminished_never_ends_on_root_letter_with_accidental() {
    for root in all_roots() {
        for degree in 0..2 {
            let notes = Mode::new(root, Scale::Diminished, degree).get_notes(true);
            let last = notes.last().unwrap();
            assert!(
                !(last.get_letter() == root.get_letter() && last.get_accidental() != NoteAccidental::Natural),
                "{} diminished {} ends in {}", root, degree, last
            );
        }
    }
}

#[test]
fn optimised_chords_still_found() {
    for line in include_str!("data/chords_baseline.txt").lines() {
        let (head, pattern) = line.split_once(": ").unwrap();
        let (head, extended) = head.rsplit_once(' ').unwrap();
        let chords = parse_mode(head).get_chords(true, extended == "true");
        assert_eq!(chords.len(), pattern.len(), "{}", head);
        for (chord, flag) in chords.iter().zip(pattern.chars()) {
            if flag == 'S' {
                assert!(chord.is_some(), "{} extended={}", head, extended);
            }
        }
    }
}
