extern crate musicmaster;

use std::convert::TryFrom;
use std::collections::HashMap;
use musicmaster::{Note, NoteLetter, Chord, NoteAccidental, ChordQuality, ChordPosition, Mode, Scale};
use musicmaster::{all_note_letters, all_note_accidentals};

#[test]
fn chord_string() {
    let root_note = Note::new(NoteLetter::C, NoteAccidental::Natural);
    let chord = Chord::new( root_note, ChordQuality::Minor, ChordPosition::Root );
    assert_eq!( chord.to_string(), String::from("Cm") );
}


#[test]
fn chord_notes() {
    let mut chord = Chord::new( Note::try_from("E").unwrap(), ChordQuality::Minor, ChordPosition::SecondInversion);
    assert!( chord.get_notes().into_iter().zip( ["B","E","G"].iter().map(|&s| Note::try_from(s).unwrap()) ).all(|elt| elt.0 == elt.1) );
    chord = Chord::new( Note::try_from("C").unwrap(), ChordQuality::Diminished, ChordPosition::Root);
    assert!( chord.get_notes().into_iter().zip( ["C","Eb","Gb"].iter().map(|&s| Note::try_from(s).unwrap()) ).all(|elt| elt.0 == elt.1) );
}

#[test]
fn chord_identify() {
    let mut notes : Vec<Note> = [ "C", "E", "A" ].iter().map(|s| Note::try_from(*s).unwrap()).collect();
    for chord in Chord::identify( &notes ).into_iter() {
        assert_eq!( chord, Chord::new( Note::new(NoteLetter::A, NoteAccidental::Natural), ChordQuality::Minor, ChordPosition::FirstInversion ) );
    }
    notes = [ "F", "Ab", "C" ].iter().map(|s| Note::try_from(*s).unwrap()).collect();
    for chord in Chord::identify( &notes ).into_iter() {
        assert_eq!( chord, Chord::new( Note::new(NoteLetter::F, NoteAccidental::Natural), ChordQuality::Minor, ChordPosition::Root ) );
    }
    notes = [ "C", "Eb", "Gb", "A" ].iter().map(|s| Note::try_from(*s).unwrap()).collect();
    for chord in Chord::identify( &notes ).into_iter() {
        assert_eq!( chord, Chord::new( Note::new(NoteLetter::C, NoteAccidental::Natural), ChordQuality::DiminishedSeventh, ChordPosition::Root ) );
    }
}

fn qualities() -> Vec<ChordQuality> {
    use ChordQuality::*;
    vec![
        Major, Minor, Diminished, Augmented, SuspendedTwo, SuspendedFour, FlatFive, SuspendedTwoFlatFive,
        DominantSeventh, MajorSeventh, MinorSeventh, DiminishedSeventh, AugmentedSeventh, MajorSeventhFlatFive,
        MinorSeventhFlatFive, DominantSeventhFlatFive, MinorMajorSeventh, AugmentedMajorSeventh, SuspendedTwoSuspendedFour
    ]
}

fn positions() -> Vec<ChordPosition> {
    vec![ChordPosition::Root, ChordPosition::FirstInversion, ChordPosition::SecondInversion, ChordPosition::ThirdInversion]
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

fn letter_position(letter: NoteLetter) -> usize {
    all_note_letters().iter().position(|&l| l == letter).unwrap()
}

fn letter_steps(quality: ChordQuality) -> Vec<usize> {
    use ChordQuality::*;
    match quality {
        Major | Minor | Diminished | Augmented | FlatFive => vec![0, 2, 4],
        SuspendedTwo | SuspendedTwoFlatFive => vec![0, 1, 4],
        SuspendedFour => vec![0, 3, 4],
        SuspendedTwoSuspendedFour => vec![0, 1, 3, 4],
        _ => vec![0, 2, 4, 6]
    }
}

fn spell(chord: &Chord) -> String {
    chord.get_notes().iter().map(|n| n.to_string()).collect::<Vec<_>>().join(" ")
}

#[test]
fn chord_spelling_examples() {
    let chord = |root: &str, quality| Chord::new( Note::try_from(root).unwrap(), quality, ChordPosition::Root );
    assert_eq!( spell(&chord("C", ChordQuality::MinorSeventh)), "C Eb G Bb" );
    assert_eq!( spell(&chord("Eb", ChordQuality::MajorSeventh)), "Eb G Bb D" );
    assert_eq!( spell(&chord("G", ChordQuality::Diminished)), "G Bb Db" );
    assert_eq!( spell(&chord("C", ChordQuality::SuspendedTwo)), "C D G" );
    assert_eq!( spell(&chord("C", ChordQuality::SuspendedFour)), "C F G" );
    assert_eq!( spell(&chord("C", ChordQuality::SuspendedTwoSuspendedFour)), "C D F G" );
    assert_eq!( spell(&chord("C", ChordQuality::DominantSeventhFlatFive)), "C E Gb Bb" );
    assert_eq!( spell(&chord("C", ChordQuality::DiminishedSeventh)), "C Eb Gb A" );
    assert_eq!( spell(&chord("D#", ChordQuality::Major)), "D# G A#" );
    let inversion = Chord::new( Note::try_from("Eb").unwrap(), ChordQuality::MajorSeventh, ChordPosition::FirstInversion );
    assert_eq!( spell(&inversion), "G Bb D Eb" );
}

#[test]
fn chord_notes_keep_pitches() {
    let mut expected : HashMap<String, String> = HashMap::new();
    for line in include_str!("data/chord_pitches_baseline.txt").lines() {
        let (key, pitches) = line.split_once(": ").unwrap();
        expected.insert( key.to_string(), pitches.to_string() );
    }
    let mut checked = 0;
    for root in all_roots() {
        for quality in qualities() {
            for position in positions() {
                let key = format!("{} {:?} {:?}", root, quality, position);
                let pitches = Chord::new(root, quality, position).get_notes().iter()
                    .map(|n| n.get_index().to_string())
                    .collect::<Vec<_>>()
                    .join(" ");
                assert_eq!( pitches, expected[&key], "{}", key );
                checked += 1;
            }
        }
    }
    assert_eq!( checked, expected.len() );
}

#[test]
fn chord_letters_step_by_thirds() {
    let mut fallbacks_all = 0;
    let mut fallbacks_common = 0;
    for root in all_roots() {
        let common = ["C","C#","Db","D","D#","Eb","E","F","F#","Gb","G","G#","Ab","A","A#","Bb","B"].contains(&root.to_string().as_str());
        for quality in qualities() {
            let chord = Chord::new(root, quality, ChordPosition::Root);
            let notes = chord.get_notes();
            let steps = letter_steps(quality);
            assert_eq!( notes.len(), steps.len() );
            assert_eq!( notes[0].to_string(), root.to_string() );
            let mut fell_back = false;
            for (i, note) in notes.iter().enumerate() {
                let target = (letter_position(root.get_letter()) + steps[i]) % 7;
                let actual = letter_position(note.get_letter());
                let exists = all_note_accidentals().iter()
                    .any(|&acc| Note::new(all_note_letters()[target], acc) == *note);
                if exists {
                    assert_eq!( actual, target, "{} {:?} tone {}", root, quality, i );
                } else {
                    let gap = (actual + 7 - target) % 7;
                    assert_eq!( gap.min(7 - gap), 1, "{} {:?} tone {} fallback", root, quality, i );
                    fell_back = true;
                }
            }
            if fell_back {
                fallbacks_all += 1;
                if common { fallbacks_common += 1; }
            }
        }
    }
    assert_eq!( fallbacks_all, 124 );
    assert_eq!( fallbacks_common, 69 );
}

#[test]
fn chord_inversions_rotate_root_position() {
    for root in all_roots() {
        for quality in qualities() {
            let base = Chord::new(root, quality, ChordPosition::Root).get_notes();
            for (shift, position) in positions().into_iter().enumerate() {
                let notes = Chord::new(root, quality, position).get_notes();
                let rotated : Vec<String> = base.iter().cycle().skip(shift).take(base.len()).map(|n| n.to_string()).collect();
                assert_eq!( notes.iter().map(|n| n.to_string()).collect::<Vec<_>>(), rotated );
            }
        }
    }
}

#[test]
fn mode_chords_unchanged() {
    let mut checked = 0;
    for line in include_str!("data/mode_chords_baseline.txt").lines() {
        let (head, expected) = line.split_once(": ").unwrap();
        let p : Vec<&str> = head.split(' ').collect();
        let mode = Mode::new( Note::try_from(p[0]).unwrap(), Scale::try_from(p[1]).unwrap(), p[2].parse().unwrap() );
        let chords = mode.get_chords( p[3] == "true", p[4] == "true" );
        let actual = chords.iter()
            .map(|c| match c {
                Some(c) => {
                    let debug = format!("{:?}", c);
                    format!("{}/{}", c, debug.rsplit("position: ").next().unwrap().trim_end_matches(" }"))
                },
                None => String::from("-")
            })
            .collect::<Vec<_>>()
            .join(" ; ");
        assert_eq!( actual, expected, "{}", head );
        checked += 1;
    }
    assert_eq!( checked, 2652 );
}
