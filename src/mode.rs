use std::fmt;
use std::convert::TryFrom;
use crate::{Note, NoteLetter, NoteAccidental, Interval, Chord, all_note_letters, all_note_accidentals};

#[derive(Debug, PartialEq, Clone)]
pub enum Scale{
    Major,
    MelodicMinor,
    HarmonicMajor,
    HarmonicMinor,
    DoubleHarmonic,
    Diminished,
    WholeTone,
    Chromatic
}

pub fn get_mode_names(scale: &Scale) -> Vec<&'static str> {
    match scale {
        Scale::Major => vec!["Major","Dorian","Phrygian","Lydian","Mixolydian","Aeolian","Locrian"],
        Scale::MelodicMinor => vec!["Melodic Minor","Assyrian","Lydian Augmented","Overtone","Hindu","Half-Diminished","Altered"],
        Scale::HarmonicMinor => vec!["Harmonic Minor","Locrian #6","Ionian #5","Ukrainian Dorian","Phrygian Dominant","Lydian #2","Super Locrian bb7"],
        Scale::Diminished => vec!["Diminished","Dominant Diminished"],
        Scale::WholeTone => vec!["Whole Tone"],
        Scale::HarmonicMajor => vec!["Harmonic Major","Dorian b5","Phrygian b4","Lydian b3","Mixolydian b2","Lydian Aug #2","Locrian bb7"],
        Scale::DoubleHarmonic => vec!["Double Harmonic","Lydian #2 #6","UltraPhrygian","Hungarian Minor","Oriental","Ionian Aug #2","Locrian bb3 bb7"],
        Scale::Chromatic => vec!["Chromatic"]
    }
}

impl TryFrom<&str> for Scale {
    type Error = &'static str;
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value {
            "Major" => Ok( Self::Major ),
            "MelodicMinor" => Ok( Self::MelodicMinor ),
            "HarmonicMajor" => Ok( Self::HarmonicMajor ),
            "HarmonicMinor" => Ok( Self::HarmonicMinor ),
            "DoubleHarmonic" => Ok( Self::DoubleHarmonic ),
            "Diminished" => Ok( Self::Diminished ),
            "WholeTone" => Ok( Self::WholeTone ),
            "Chromatic" => Ok( Self::Chromatic ),
            _ => Err("No Scale found by this name")
        }
    }
}

impl fmt::Display for Scale {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Major => write!(f, "Major"),
            Self::MelodicMinor => write!(f, "MelodicMinor"),
            Self::HarmonicMajor => write!(f, "HarmonicMajor"),
            Self::HarmonicMinor => write!(f, "HarmonicMinor"),
            Self::DoubleHarmonic => write!(f, "DoubleHarmonic"),
            Self::Diminished => write!(f, "Diminished"),
            Self::WholeTone => write!(f, "WholeTone"),
            Self::Chromatic => write!(f, "Chromatic")
        }
    }
}

pub fn all_scales() -> Vec<Scale> {
    vec![
        Scale::Major,
        Scale::MelodicMinor,
        Scale::HarmonicMajor,
        Scale::HarmonicMinor,
        Scale::DoubleHarmonic,
        Scale::Diminished,
        Scale::WholeTone,
        Scale::Chromatic
    ]
}

#[derive(Debug, Clone)]
pub struct Mode {
    root_note: Note,
    scale: Scale,
    degree: usize
}

/// Represents a musical Scale
impl Mode {
    
    /// Creates a Scale based on names and intervals
    pub fn new(root_note: Note, scale: Scale, degree: usize ) -> Self {
        Mode{ root_note: root_note, scale: scale, degree: degree }
    }

    /// Get note intervals
    pub fn get_intervals(&self) -> Vec<Interval> {
        let interval_names : Vec<&str> = match self.scale {
            Scale::Major => vec!["M2","M2","m2","M2","M2","M2","m2"],
            Scale::MelodicMinor => vec!["M2","m2","M2","M2","M2","M2","m2"],
            Scale::HarmonicMinor => vec!["M2","m2","M2","M2","m2","m3","m2"],
            Scale::Diminished => vec!["M2","m2","M2","m2","M2","m2","M2","m2"],
            Scale::WholeTone => std::iter::repeat("M2").take(6).collect(),
            Scale::HarmonicMajor => vec!["M2","M2","m2","M2","m2","m3","m2"],
            Scale::DoubleHarmonic => vec!["m2","m3","m2","M2","m2","m3","m2"],
            Scale::Chromatic => std::iter::repeat("m2").take(10).collect()
        };
        let intervals : Vec<Interval> = interval_names.iter()
            .cycle()
            .skip( self.degree )
            .take( interval_names.len() - 1 )
            .map(|s| Interval::from_name(s).unwrap() )
            .collect();
        intervals
    }

    /// Find Scales containing all notes provided
    pub fn identify(notes: &Vec<Note>) -> Vec<Self> {
        let mut res : Vec<Self> = Vec::new();
        for scale in all_scales().into_iter() {
            let num_modes = get_mode_names( &scale ).len();
            for degree in 0..num_modes {
                for note in notes.iter().skip(1) {
                    let mode = Self::new(note.clone(), scale.clone(), degree);
                    if mode.get_notes(false).iter().zip( notes.iter() ).all(|elt| elt.0 == elt.1) {
                        res.push( mode );
                    }
                }
            }
        }
        res
    }

    /// Prints the numeral of the Chord in the Scale if it exists
    pub fn chord_numeral(&self, chord: &Chord) -> Option<String> {
        if self.contains_notes( &chord.get_notes() ) {
            let index = self.get_note_index( &chord.get_root() ).unwrap();
            return Some( chord.as_numeral( &self.root_note, index ) );
        }
        None
    }

    /// Get the notes of the scale.
    ///
    /// With `optimise = false` every note is spelled by repeatedly stepping up a semitone
    /// (naturals and sharps only, except where `Note::next` picks otherwise).
    ///
    /// With `optimise = true` the pitches are the same but each note is respelled by a search
    /// over its single-accidental spellings (natural, sharp or flat; never double accidentals).
    /// The root keeps the spelling it was given. A spelling is valid when:
    /// 1. Letters never go backwards, counting cyclically from the root's letter, so the
    ///    sequence never wraps back onto the root's letter.
    /// 2. It uses as many distinct letters as possible: `min(n, 7)` for a scale of `n` notes.
    ///    Heptatonic scales therefore get one letter per degree, 8-note scales repeat one
    ///    letter, and 6-note scales skip one.
    ///
    /// Among valid spellings the best is chosen by comparing, in order:
    /// 1. Fewest letters short of `min(n, 7)`. This relaxes rule 2 only when no spelling meets
    ///    it (e.g. Gb Dorian would need Bbb), one letter at a time.
    /// 2. Fewest notes after the root that reuse the root's letter with an accidental
    ///    (C diminished must not end on Cb or C#).
    /// 3. Fewest accidentals against the preferred direction: flats for a flat root, sharps
    ///    for a sharp root. A natural root tries both directions and keeps the better result,
    ///    sharps winning a tie.
    /// 4. Fewest accidentals.
    /// 5. Remaining ties go to the spelling whose repeated or skipped letters come earliest.
    ///
    /// If no spelling satisfies rule 1 (e.g. D# melodic minor, whose last note D natural would
    /// need C##), the last note may sit on the root's letter an octave up, and the same
    /// comparison applies. If that fails too, the unoptimised spelling is returned.
    pub fn get_notes(&self, optimise: bool) -> Vec<Note> {
        let intervals = self.get_intervals(); 
        let mut res = vec![ self.root_note.clone() ];
        for i in 0..intervals.len() {
            let note = intervals[i].apply( &res[i] );
            res.push( note );
        }
        if optimise {
            if let Some(spelled) = spell_optimised( &self.root_note, &res ) {
                return spelled;
            }
        }
        res
    }

    /// Get scale Intervals from root note
    pub fn get_root_intervals(&self) -> Vec<Interval> {
        let mut root_intervals : Vec<Interval> = self.get_intervals().iter()
            .scan(0, |state, x| {
                *state = *state + x.get_value();
                Some( Interval::new(*state) )
            }).collect();
        root_intervals.insert(0, Interval::new(0));
        root_intervals
    }

    /// Get the chords of the scale
    pub fn get_chords(&self, optimise: bool, extended: bool) -> Vec<Option<Chord>> {
        let notes = self.get_notes(optimise);
        let notes_cycle : Vec<Note> = notes.iter()
            .cycle()
            .take(50)
            .cloned()
            .collect();
        let mut res = Vec::<Option<Chord>>::new();
        for i in 0..notes.len() {
            let first_note = notes_cycle[i].clone();
            let second_note = notes_cycle[i + 2].clone();
            let third_note = notes_cycle[i + 4].clone();
            if !extended {
                let triads = Chord::identify( &vec![first_note, second_note, third_note] );
                if triads.len() > 0 {
                    res.push( Some(triads[0].clone()) );
                } else {
                    res.push( None );
                }
            } else {
                let fourth_note = notes_cycle[i + 6].clone();

                let chords = if vec![first_note, second_note, third_note].iter().find(|&&note| note == fourth_note).is_none() {
                    Chord::identify( &vec![first_note, second_note, third_note, fourth_note] )
                } else {
                    Chord::identify( &vec![first_note, second_note, third_note] )
                };
                if chords.len() > 0 {
                    res.push( Some(chords[0].clone()) );
                } else {
                    res.push( None );
                }
            }
        }
        res
    }

    /// Checks if Scale contains all Notes provided
    pub fn contains_notes(&self, notes: &Vec<Note>) -> bool {
        notes.iter().all(|elt1| {
            self.get_notes(false).iter().any(|elt2| elt2 == elt1)
        })
    }

    /// Get position of note in the mode
    fn get_note_index(&self, note: &Note) -> Option<usize> {
        let scale_notes = self.get_notes(false);
        for elt in scale_notes.iter().enumerate() {
            if elt.1 == note {
                return Some( elt.0 );
            }
        }
        None
    }
}

type SpellingCost = (usize, usize, usize, usize);

fn letter_position(letter: NoteLetter) -> usize {
    all_note_letters().iter().position(|&l| l == letter).unwrap()
}

fn spell_optimised(root: &Note, plain: &[Note]) -> Option<Vec<Note>> {
    let directions = match root.get_accidental() {
        NoteAccidental::Flat => vec![ NoteAccidental::Flat ],
        NoteAccidental::Sharp => vec![ NoteAccidental::Sharp ],
        NoteAccidental::Natural => vec![ NoteAccidental::Sharp, NoteAccidental::Flat ]
    };
    for allow_octave_wrap in [false, true] {
        let mut best : Option<(SpellingCost, Vec<Note>)> = None;
        for &direction in directions.iter() {
            if let Some(found) = search_spelling( root, plain, direction, allow_octave_wrap ) {
                if best.as_ref().map_or(true, |b| found.0 < b.0) {
                    best = Some( found );
                }
            }
        }
        if best.is_some() {
            return best.map(|b| b.1);
        }
    }
    None
}

struct SpellingSearch {
    target_letters: usize,
    direction: NoteAccidental,
    candidates: Vec<Vec<(usize, Note)>>,
    best: Option<(SpellingCost, Vec<Note>)>
}

fn search_spelling(root: &Note, plain: &[Note], direction: NoteAccidental, allow_octave_wrap: bool) -> Option<(SpellingCost, Vec<Note>)> {
    let root_position = letter_position( root.get_letter() );
    let accidental_rank = |accidental: NoteAccidental| {
        if accidental == NoteAccidental::Natural { 0 } else if accidental == direction { 1 } else { 2 }
    };
    let candidates : Vec<Vec<(usize, Note)>> = plain.iter().skip(1)
        .map(|pitch| {
            let mut options : Vec<(usize, Note)> = Vec::new();
            for letter in all_note_letters() {
                for accidental in all_note_accidentals() {
                    let note = Note::new( letter, accidental );
                    if note == *pitch {
                        let position = (letter_position(letter) + 7 - root_position) % 7;
                        options.push( (position, note) );
                        if allow_octave_wrap && position == 0 {
                            options.push( (7, note) );
                        }
                    }
                }
            }
            options.sort_by_key(|(position, note)| (*position, accidental_rank(note.get_accidental())));
            options
        })
        .collect();
    let mut search = SpellingSearch {
        target_letters: plain.len().min(7),
        direction: direction,
        candidates: candidates,
        best: None
    };
    let mut current = vec![ root.clone() ];
    search.descend( &mut current, 0, 1, 0, 0, 0 );
    search.best
}

impl SpellingSearch {
    fn descend(&mut self, current: &mut Vec<Note>, last_position: usize, seen: u8, root_letter_reuse: usize, accidentals: usize, against: usize) {
        let idx = current.len() - 1;
        if idx == self.candidates.len() {
            let cost = (self.target_letters - seen.count_ones() as usize, root_letter_reuse, against, accidentals);
            if self.best.as_ref().map_or(true, |b| cost < b.0) {
                self.best = Some( (cost, current.clone()) );
            }
            return;
        }
        for k in 0..self.candidates[idx].len() {
            let (position, note) = self.candidates[idx][k];
            if position < last_position { continue; }
            let accidental = note.get_accidental();
            let is_accidental = accidental != NoteAccidental::Natural;
            current.push( note );
            self.descend(
                current,
                position,
                seen | (1 << (position % 7)),
                root_letter_reuse + if position % 7 == 0 && is_accidental { 1 } else { 0 },
                accidentals + if is_accidental { 1 } else { 0 },
                against + if is_accidental && accidental != self.direction { 1 } else { 0 }
            );
            current.pop();
        }
    }
}

impl fmt::Display for Mode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", self.root_note, get_mode_names(&self.scale)[self.degree])
    }
}