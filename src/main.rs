use std::collections::HashMap;
use std::collections::HashSet;
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use rand::{
    rng,
    seq::{IndexedRandom, SliceRandom},
};
use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Wrap},
};

#[derive(Clone, Copy, Debug)]
struct Verb {
    french: &'static str,
    base: &'static str,
    preterite: &'static str,
    past_participle: &'static str,
    category: &'static str,
}

const VERBS: &[Verb] = &[
    Verb {
        french: "coûter",
        base: "cost",
        preterite: "cost",
        past_participle: "cost",
        category: "3 formes identiques",
    },
    Verb {
        french: "couper",
        base: "cut",
        preterite: "cut",
        past_participle: "cut",
        category: "3 formes identiques",
    },
    Verb {
        french: "taper",
        base: "hit",
        preterite: "hit",
        past_participle: "hit",
        category: "3 formes identiques",
    },
    Verb {
        french: "blesser, faire mal",
        base: "hurt",
        preterite: "hurt",
        past_participle: "hurt",
        category: "3 formes identiques",
    },
    Verb {
        french: "laisser",
        base: "let",
        preterite: "let",
        past_participle: "let",
        category: "3 formes identiques",
    },
    Verb {
        french: "mettre, poser",
        base: "put",
        preterite: "put",
        past_participle: "put",
        category: "3 formes identiques",
    },
    Verb {
        french: "lire",
        base: "read",
        preterite: "read",
        past_participle: "read",
        category: "3 formes identiques",
    },
    Verb {
        french: "placer, installer",
        base: "set",
        preterite: "set",
        past_participle: "set",
        category: "3 formes identiques",
    },
    Verb {
        french: "fermer",
        base: "shut",
        preterite: "shut",
        past_participle: "shut",
        category: "3 formes identiques",
    },
    Verb {
        french: "apporter",
        base: "bring",
        preterite: "brought",
        past_participle: "brought",
        category: "Prétérit = Participe passé",
    },
    Verb {
        french: "construire",
        base: "build",
        preterite: "built",
        past_participle: "built",
        category: "Prétérit = Participe passé",
    },
    Verb {
        french: "acheter",
        base: "buy",
        preterite: "bought",
        past_participle: "bought",
        category: "Prétérit = Participe passé",
    },
    Verb {
        french: "attraper",
        base: "catch",
        preterite: "caught",
        past_participle: "caught",
        category: "Prétérit = Participe passé",
    },
    Verb {
        french: "rêver",
        base: "dream",
        preterite: "dreamt / dreamed",
        past_participle: "dreamt / dreamed",
        category: "Prétérit = Participe passé",
    },
    Verb {
        french: "nourrir",
        base: "feed",
        preterite: "fed",
        past_participle: "fed",
        category: "Prétérit = Participe passé",
    },
    Verb {
        french: "sentir (se), éprouver",
        base: "feel",
        preterite: "felt",
        past_participle: "felt",
        category: "Prétérit = Participe passé",
    },
    Verb {
        french: "battre (se), combattre",
        base: "fight",
        preterite: "fought",
        past_participle: "fought",
        category: "Prétérit = Participe passé",
    },
    Verb {
        french: "trouver",
        base: "find",
        preterite: "found",
        past_participle: "found",
        category: "Prétérit = Participe passé",
    },
    Verb {
        french: "obtenir",
        base: "get",
        preterite: "got",
        past_participle: "got",
        category: "Prétérit = Participe passé",
    },
    Verb {
        french: "accrocher, suspendre",
        base: "hang",
        preterite: "hung",
        past_participle: "hung",
        category: "Prétérit = Participe passé",
    },
    Verb {
        french: "avoir",
        base: "have",
        preterite: "had",
        past_participle: "had",
        category: "Prétérit = Participe passé",
    },
    Verb {
        french: "entendre",
        base: "hear",
        preterite: "heard",
        past_participle: "heard",
        category: "Prétérit = Participe passé",
    },
    Verb {
        french: "tenir",
        base: "hold",
        preterite: "held",
        past_participle: "held",
        category: "Prétérit = Participe passé",
    },
    Verb {
        french: "garder",
        base: "keep",
        preterite: "kept",
        past_participle: "kept",
        category: "Prétérit = Participe passé",
    },
    Verb {
        french: "mener, guider",
        base: "lead",
        preterite: "led",
        past_participle: "led",
        category: "Prétérit = Participe passé",
    },
    Verb {
        french: "apprendre",
        base: "learn",
        preterite: "learnt / learned",
        past_participle: "learnt / learned",
        category: "Prétérit = Participe passé",
    },
    Verb {
        french: "laisser, partir",
        base: "leave",
        preterite: "left",
        past_participle: "left",
        category: "Prétérit = Participe passé",
    },
    Verb {
        french: "prêter",
        base: "lend",
        preterite: "lent",
        past_participle: "lent",
        category: "Prétérit = Participe passé",
    },
    Verb {
        french: "perdre",
        base: "lose",
        preterite: "lost",
        past_participle: "lost",
        category: "Prétérit = Participe passé",
    },
    Verb {
        french: "faire, fabriquer",
        base: "make",
        preterite: "made",
        past_participle: "made",
        category: "Prétérit = Participe passé",
    },
    Verb {
        french: "signifier",
        base: "mean",
        preterite: "meant",
        past_participle: "meant",
        category: "Prétérit = Participe passé",
    },
    Verb {
        french: "rencontrer (se)",
        base: "meet",
        preterite: "met",
        past_participle: "met",
        category: "Prétérit = Participe passé",
    },
    Verb {
        french: "payer",
        base: "pay",
        preterite: "paid",
        past_participle: "paid",
        category: "Prétérit = Participe passé",
    },
    Verb {
        french: "dire",
        base: "say",
        preterite: "said",
        past_participle: "said",
        category: "Prétérit = Participe passé",
    },
    Verb {
        french: "envoyer",
        base: "send",
        preterite: "sent",
        past_participle: "sent",
        category: "Prétérit = Participe passé",
    },
    Verb {
        french: "être assis(e)",
        base: "sit",
        preterite: "sat",
        past_participle: "sat",
        category: "Prétérit = Participe passé",
    },
    Verb {
        french: "devenir",
        base: "become",
        preterite: "became",
        past_participle: "become",
        category: "2 formes identiques",
    },
    Verb {
        french: "venir",
        base: "come",
        preterite: "came",
        past_participle: "come",
        category: "2 formes identiques",
    },
    Verb {
        french: "courir",
        base: "run",
        preterite: "ran",
        past_participle: "run",
        category: "2 formes identiques",
    },
    Verb {
        french: "dormir",
        base: "sleep",
        preterite: "slept",
        past_participle: "slept",
        category: "2 formes identiques",
    },
    Verb {
        french: "dépenser, passer du temps",
        base: "spend",
        preterite: "spent",
        past_participle: "spent",
        category: "2 formes identiques",
    },
    Verb {
        french: "être debout",
        base: "stand",
        preterite: "stood",
        past_participle: "stood",
        category: "2 formes identiques",
    },
    Verb {
        french: "balayer",
        base: "sweep",
        preterite: "swept",
        past_participle: "swept",
        category: "2 formes identiques",
    },
    Verb {
        french: "enseigner",
        base: "teach",
        preterite: "taught",
        past_participle: "taught",
        category: "2 formes identiques",
    },
    Verb {
        french: "dire, raconter",
        base: "tell",
        preterite: "told",
        past_participle: "told",
        category: "2 formes identiques",
    },
    Verb {
        french: "penser",
        base: "think",
        preterite: "thought",
        past_participle: "thought",
        category: "2 formes identiques",
    },
    Verb {
        french: "comprendre",
        base: "understand",
        preterite: "understood",
        past_participle: "understood",
        category: "2 formes identiques",
    },
    Verb {
        french: "gagner",
        base: "win",
        preterite: "won",
        past_participle: "won",
        category: "2 formes identiques",
    },
    Verb {
        french: "être",
        base: "be",
        preterite: "was / were",
        past_participle: "been",
        category: "3 formes différentes",
    },
    Verb {
        french: "porter, supporter",
        base: "bear",
        preterite: "bore",
        past_participle: "borne",
        category: "3 formes différentes",
    },
    Verb {
        french: "commencer",
        base: "begin",
        preterite: "began",
        past_participle: "begun",
        category: "3 formes différentes",
    },
    Verb {
        french: "mordre",
        base: "bite",
        preterite: "bit",
        past_participle: "bitten",
        category: "3 formes différentes",
    },
    Verb {
        french: "casser",
        base: "break",
        preterite: "broke",
        past_participle: "broken",
        category: "3 formes différentes",
    },
    Verb {
        french: "choisir",
        base: "choose",
        preterite: "chose",
        past_participle: "chosen",
        category: "3 formes différentes",
    },
    Verb {
        french: "faire",
        base: "do",
        preterite: "did",
        past_participle: "done",
        category: "3 formes différentes",
    },
    Verb {
        french: "dessiner",
        base: "draw",
        preterite: "drew",
        past_participle: "drawn",
        category: "3 formes différentes",
    },
    Verb {
        french: "boire",
        base: "drink",
        preterite: "drank",
        past_participle: "drunk",
        category: "3 formes différentes",
    },
    Verb {
        french: "conduire",
        base: "drive",
        preterite: "drove",
        past_participle: "driven",
        category: "3 formes différentes",
    },
    Verb {
        french: "manger",
        base: "eat",
        preterite: "ate",
        past_participle: "eaten",
        category: "3 formes différentes",
    },
    Verb {
        french: "tomber",
        base: "fall",
        preterite: "fell",
        past_participle: "fallen",
        category: "3 formes différentes",
    },
    Verb {
        french: "voler",
        base: "fly",
        preterite: "flew",
        past_participle: "flown",
        category: "3 formes différentes",
    },
    Verb {
        french: "oublier",
        base: "forget",
        preterite: "forgot",
        past_participle: "forgotten",
        category: "3 formes différentes",
    },
    Verb {
        french: "donner",
        base: "give",
        preterite: "gave",
        past_participle: "given",
        category: "3 formes différentes",
    },
    Verb {
        french: "aller",
        base: "go",
        preterite: "went",
        past_participle: "gone",
        category: "3 formes différentes",
    },
    Verb {
        french: "grandir, pousser",
        base: "grow",
        preterite: "grew",
        past_participle: "grown",
        category: "3 formes différentes",
    },
    Verb {
        french: "cacher",
        base: "hide",
        preterite: "hid",
        past_participle: "hidden",
        category: "3 formes différentes",
    },
    Verb {
        french: "connaître, savoir",
        base: "know",
        preterite: "knew",
        past_participle: "known",
        category: "3 formes différentes",
    },
    Verb {
        french: "être étendu(e), allongé(e)",
        base: "lie",
        preterite: "lay",
        past_participle: "lain",
        category: "3 formes différentes",
    },
    Verb {
        french: "monter, chevaucher",
        base: "ride",
        preterite: "rode",
        past_participle: "ridden",
        category: "3 formes différentes",
    },
    Verb {
        french: "sonner, téléphoner",
        base: "ring",
        preterite: "rang",
        past_participle: "rung",
        category: "3 formes différentes",
    },
    Verb {
        french: "lever (se)",
        base: "rise",
        preterite: "rose",
        past_participle: "risen",
        category: "3 formes différentes",
    },
    Verb {
        french: "voir",
        base: "see",
        preterite: "saw",
        past_participle: "seen",
        category: "3 formes différentes",
    },
    Verb {
        french: "montrer",
        base: "show",
        preterite: "showed",
        past_participle: "shown",
        category: "3 formes différentes",
    },
    Verb {
        french: "chanter",
        base: "sing",
        preterite: "sang",
        past_participle: "sung",
        category: "3 formes différentes",
    },
    Verb {
        french: "parler",
        base: "speak",
        preterite: "spoke",
        past_participle: "spoken",
        category: "3 formes différentes",
    },
    Verb {
        french: "dérober",
        base: "steal",
        preterite: "stole",
        past_participle: "stolen",
        category: "3 formes différentes",
    },
    Verb {
        french: "jurer",
        base: "swear",
        preterite: "swore",
        past_participle: "sworn",
        category: "3 formes différentes",
    },
    Verb {
        french: "nager",
        base: "swim",
        preterite: "swam",
        past_participle: "swum",
        category: "3 formes différentes",
    },
    Verb {
        french: "prendre",
        base: "take",
        preterite: "took",
        past_participle: "taken",
        category: "3 formes différentes",
    },
    Verb {
        french: "jeter",
        base: "throw",
        preterite: "threw",
        past_participle: "thrown",
        category: "3 formes différentes",
    },
    Verb {
        french: "réveiller (se)",
        base: "wake",
        preterite: "woke",
        past_participle: "woken",
        category: "3 formes différentes",
    },
    Verb {
        french: "porter",
        base: "wear",
        preterite: "wore",
        past_participle: "worn",
        category: "3 formes différentes",
    },
    Verb {
        french: "écrire",
        base: "write",
        preterite: "wrote",
        past_participle: "written",
        category: "3 formes différentes",
    },
];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Progress {
    streak: u32,
    interval_seconds: u64,
    due_at: i64,
}

struct App {
    remaining: Vec<Verb>,
    current: Option<Verb>,
    revealed: bool,
    answers: [String; 2],
    focused_answer: usize,
    completed: usize,
    session_total: usize,
    progress: HashMap<&'static str, Progress>,
    state_path: Option<PathBuf>,
    muted: bool,
    feedback: String,
}

fn initial_progress() -> HashMap<&'static str, Progress> {
    VERBS
        .iter()
        .map(|verb| (verb.base, Progress::default()))
        .collect()
}

fn unix_time_seconds() -> i64 {
    match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(duration) => duration.as_secs() as i64,
        Err(error) => -(error.duration().as_secs() as i64),
    }
}

fn progress_file_path() -> io::Result<PathBuf> {
    if let Some(path) = std::env::var_os("XDG_STATE_HOME") {
        return Ok(PathBuf::from(path).join("anglais").join("progress.tsv"));
    }
    if let Some(path) = std::env::var_os("APPDATA") {
        return Ok(PathBuf::from(path).join("anglais").join("progress.tsv"));
    }
    if let Some(path) = std::env::var_os("HOME") {
        return Ok(PathBuf::from(path)
            .join(".local")
            .join("state")
            .join("anglais")
            .join("progress.tsv"));
    }
    Err(io::Error::new(
        io::ErrorKind::NotFound,
        "impossible de trouver un répertoire de données utilisateur",
    ))
}

fn load_progress(path: &Path) -> io::Result<HashMap<&'static str, Progress>> {
    let mut progress = initial_progress();
    let file = match File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(progress),
        Err(error) => return Err(error),
    };
    let mut lines = BufReader::new(file).lines();
    let header = lines
        .next()
        .transpose()?
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "fichier de progression vide"))?;
    if header != "anglais-progress-v1" {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "version du fichier de progression inconnue",
        ));
    }

    let mut seen = HashSet::new();
    for (index, line) in lines.enumerate() {
        let line_number = index + 2;
        let line = line?;
        let fields: Vec<_> = line.split('\t').collect();
        if fields.len() != 4 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("ligne {line_number} invalide dans le fichier de progression"),
            ));
        }
        let Some(verb) = VERBS.iter().find(|verb| verb.base == fields[0]) else {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("verbe inconnu à la ligne {line_number}"),
            ));
        };
        if !seen.insert(verb.base) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("verbe dupliqué à la ligne {line_number}"),
            ));
        }
        let stored = Progress {
            streak: fields[1].parse().map_err(|_| {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("série invalide à la ligne {line_number}"),
                )
            })?,
            interval_seconds: fields[2].parse().map_err(|_| {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("intervalle invalide à la ligne {line_number}"),
                )
            })?,
            due_at: fields[3].parse().map_err(|_| {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("échéance invalide à la ligne {line_number}"),
                )
            })?,
        };
        progress.insert(verb.base, stored);
    }
    Ok(progress)
}

fn save_progress(path: &Path, progress: &HashMap<&'static str, Progress>) -> io::Result<()> {
    let parent = path.parent().ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "le chemin de progression doit avoir un répertoire parent",
        )
    })?;
    fs::create_dir_all(parent)?;
    let temporary_path = path.with_extension(format!("tmp-{}", std::process::id()));
    let mut file = OpenOptions::new()
        .create(true)
        .truncate(true)
        .write(true)
        .open(&temporary_path)?;
    writeln!(file, "anglais-progress-v1")?;
    for verb in VERBS {
        let item = progress.get(verb.base).ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                format!("progression absente pour {}", verb.base),
            )
        })?;
        writeln!(
            file,
            "{}\t{}\t{}\t{}",
            verb.base, item.streak, item.interval_seconds, item.due_at
        )?;
    }
    file.sync_all()?;
    drop(file);
    fs::rename(temporary_path, path)
}

fn apply_review(progress: &mut Progress, correct: bool, now: i64) {
    if correct {
        progress.streak = progress.streak.saturating_add(1);
        progress.interval_seconds = match progress.streak {
            1 => 24 * 60 * 60,
            2 => 3 * 24 * 60 * 60,
            3 => 7 * 24 * 60 * 60,
            _ => progress
                .interval_seconds
                .saturating_mul(2)
                .min(30 * 24 * 60 * 60),
        };
    } else {
        progress.streak = 0;
        progress.interval_seconds = 10 * 60;
    }
    progress.due_at = now.saturating_add(progress.interval_seconds as i64);
}

fn matches_form(answer: &str, expected: &str) -> bool {
    expected
        .split('/')
        .any(|alternative| alternative.trim().eq_ignore_ascii_case(answer.trim()))
}

fn speech_text(verb: Verb) -> String {
    format!(
        "{}, {}, {}.",
        verb.base.replace(" / ", " or ").replace('/', " or "),
        verb.preterite.replace(" / ", " or ").replace('/', " or "),
        verb.past_participle
            .replace(" / ", " or ")
            .replace('/', " or ")
    )
}

impl App {
    fn new() -> io::Result<Self> {
        let state_path = progress_file_path()?;
        let progress = load_progress(&state_path)?;
        let now = unix_time_seconds();
        let mut remaining: Vec<_> = VERBS
            .iter()
            .copied()
            .filter(|verb| progress[verb.base].due_at <= now)
            .collect();
        remaining.shuffle(&mut rng());
        let current = remaining.first().copied();
        let session_total = remaining.len();
        Ok(Self {
            remaining,
            current,
            revealed: false,
            answers: [String::new(), String::new()],
            focused_answer: 0,
            completed: 0,
            session_total,
            progress,
            state_path: Some(state_path),
            muted: true,
            feedback: String::new(),
        })
    }

    fn restart(&mut self) {
        let now = unix_time_seconds();
        self.remaining = VERBS
            .iter()
            .copied()
            .filter(|verb| self.progress[verb.base].due_at <= now)
            .collect();
        self.remaining.shuffle(&mut rng());
        self.current = self.remaining.first().copied();
        self.completed = 0;
        self.session_total = self.remaining.len();
        self.revealed = false;
        self.answers = [String::new(), String::new()];
        self.focused_answer = 0;
        self.feedback = "Nouvelle session démarrée !".to_string();
    }

    fn reveal(&mut self) {
        if self.current.is_some() && !self.revealed {
            if let Some(verb) = self.current {
                apply_review(
                    self.progress.entry(verb.base).or_default(),
                    false,
                    unix_time_seconds(),
                );
            }
            self.revealed = true;
            self.feedback = "Solution affichée sans réponse.".to_string();
            self.persist_progress();
            self.speak();
        }
    }

    fn submit_answer(&mut self) {
        if self.revealed {
            return;
        }
        let Some(verb) = self.current else { return };
        if self.answers.iter().any(|answer| answer.trim().is_empty()) {
            self.feedback = "Renseigne les deux formes avant de valider.".to_string();
            return;
        }
        let correct = matches_form(&self.answers[0], verb.preterite)
            && matches_form(&self.answers[1], verb.past_participle);
        apply_review(
            self.progress.entry(verb.base).or_default(),
            correct,
            unix_time_seconds(),
        );
        self.revealed = true;
        self.feedback = if correct {
            "Bonne réponse ! Appuie sur Entrée pour continuer.".to_string()
        } else {
            "À revoir : compare ta réponse avec la solution.".to_string()
        };
        self.persist_progress();
        self.speak();
    }

    fn persist_progress(&mut self) {
        if let Some(path) = &self.state_path
            && let Err(error) = save_progress(path, &self.progress)
        {
            self.feedback = format!("{} Erreur de sauvegarde : {error}", self.feedback);
        }
    }

    fn advance(&mut self) {
        if !self.revealed {
            return;
        }
        if let Some(current) = self.current {
            self.remaining.retain(|verb| verb.base != current.base);
            self.completed += 1;
        }
        self.current = self.remaining.choose(&mut rng()).copied();
        self.revealed = false;
        self.answers = [String::new(), String::new()];
        self.focused_answer = 0;
        self.feedback.clear();
    }

    fn speak(&mut self) {
        if self.muted {
            return;
        }
        let Some(verb) = self.current else { return };
        if !self.revealed {
            return;
        }
        let text = speech_text(verb);
        let result = if let Ok(engine) = which("spd-say") {
            Command::new(engine).args(["-l", "en", "-w", &text]).spawn()
        } else if let Ok(engine) = which("say") {
            Command::new(engine).arg(&text).spawn()
        } else {
            self.feedback =
                "Aucun moteur vocal détecté. Installe spd-say (Linux) ou say (macOS).".to_string();
            return;
        };
        if let Err(error) = result {
            self.feedback = format!("Impossible de lancer la diction : {error}");
        }
    }
}

fn which(name: &str) -> io::Result<PathBuf> {
    let path = std::env::var_os("PATH").ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::NotFound,
            "variable d’environnement PATH absente",
        )
    })?;
    for dir in std::env::split_paths(&path) {
        let candidate = dir.join(name);
        if candidate.is_file() {
            return Ok(candidate);
        }
    }
    Err(io::Error::new(
        io::ErrorKind::NotFound,
        format!("{name} introuvable dans PATH"),
    ))
}

struct TerminalRestore;

impl Drop for TerminalRestore {
    fn drop(&mut self) {
        let _ = disable_raw_mode();
        let mut stdout = io::stdout();
        let _ = execute!(stdout, LeaveAlternateScreen, crossterm::cursor::Show);
    }
}

fn ui(frame: &mut Frame, app: &App) {
    let area = frame.area();
    let chunks = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(12),
        Constraint::Length(3),
    ])
    .split(area);

    let stats = format!(
        "À réviser aujourd'hui : {} / {}   |   Terminés : {}",
        app.remaining.len(),
        app.session_total,
        app.completed
    );
    frame.render_widget(
        Paragraph::new(stats)
            .alignment(Alignment::Center)
            .style(Style::new().fg(Color::Rgb(148, 163, 184))),
        chunks[0],
    );

    let card = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::new().fg(Color::Rgb(56, 189, 248)))
        .title(" Révision Verbes Irréguliers ");
    let inner = card.inner(chunks[1]);
    frame.render_widget(card, chunks[1]);

    let rows = Layout::vertical([
        Constraint::Length(2),
        Constraint::Length(2),
        Constraint::Length(2),
        Constraint::Length(2),
        Constraint::Length(2),
        Constraint::Length(2),
    ])
    .split(inner);

    if let Some(verb) = app.current {
        frame.render_widget(
            Paragraph::new("TRADUCTION EN FRANÇAIS")
                .alignment(Alignment::Center)
                .style(
                    Style::new()
                        .fg(Color::Rgb(56, 189, 248))
                        .add_modifier(Modifier::BOLD),
                ),
            rows[0],
        );
        frame.render_widget(
            Paragraph::new(format!("« {} »", verb.french))
                .alignment(Alignment::Center)
                .style(Style::new().fg(Color::White).add_modifier(Modifier::BOLD)),
            rows[1],
        );
        frame.render_widget(
            Paragraph::new(format!("Catégorie : {}", verb.category)).alignment(Alignment::Center),
            rows[2],
        );
        if app.revealed {
            frame.render_widget(
                Paragraph::new(Line::from(vec![
                    Span::raw("Prétérit : "),
                    Span::styled(
                        verb.preterite,
                        Style::new().fg(Color::Green).add_modifier(Modifier::BOLD),
                    ),
                ]))
                .alignment(Alignment::Center)
                .wrap(Wrap { trim: true }),
                rows[3],
            );
            frame.render_widget(
                Paragraph::new(Line::from(vec![
                    Span::raw("Participe passé : "),
                    Span::styled(
                        verb.past_participle,
                        Style::new().fg(Color::Green).add_modifier(Modifier::BOLD),
                    ),
                ]))
                .alignment(Alignment::Center)
                .wrap(Wrap { trim: true }),
                rows[4],
            );
            frame.render_widget(
                Paragraph::new("Appuie sur Entrée pour passer au verbe suivant.")
                    .alignment(Alignment::Center)
                    .style(Style::new().fg(Color::Yellow)),
                rows[5],
            );
        } else {
            frame.render_widget(
                Paragraph::new(app.answers[0].as_str())
                    .block(Block::default().borders(Borders::ALL).title("Prétérit"))
                    .style(if app.focused_answer == 0 {
                        Style::new().fg(Color::Yellow)
                    } else {
                        Style::new().fg(Color::DarkGray)
                    }),
                rows[3],
            );
            frame.render_widget(
                Paragraph::new(app.answers[1].as_str())
                    .block(
                        Block::default()
                            .borders(Borders::ALL)
                            .title("Participe passé"),
                    )
                    .style(if app.focused_answer == 1 {
                        Style::new().fg(Color::Yellow)
                    } else {
                        Style::new().fg(Color::DarkGray)
                    }),
                rows[4],
            );
            frame.render_widget(
                Paragraph::new(
                    "Tab : changer de champ   |   Entrée : vérifier   |   Espace : afficher",
                )
                .alignment(Alignment::Center)
                .style(Style::new().fg(Color::DarkGray)),
                rows[5],
            );
        }
    } else {
        let (message, color) = if app.session_total == 0 {
            (
                "Aucun verbe à réviser pour le moment. Reviens plus tard !",
                Color::Cyan,
            )
        } else {
            (
                "🎉 Bravo ! Tous les verbes de la session ont été révisés !",
                Color::Green,
            )
        };
        frame.render_widget(
            Paragraph::new(message)
                .alignment(Alignment::Center)
                .style(Style::new().fg(color).add_modifier(Modifier::BOLD)),
            rows[1],
        );
    }

    if !app.feedback.is_empty() {
        let feedback = Paragraph::new(app.feedback.as_str()).alignment(Alignment::Center);
        let feedback_area = ratatui::layout::Rect::new(
            chunks[1].x,
            chunks[1].bottom().saturating_sub(2),
            chunks[1].width,
            1,
        );
        frame.render_widget(feedback, feedback_area);
    }

    let help = format!(
        "L : Lire   |   M : Diction {}   |   F5 : Recommencer   |   Q : Quitter / Échap : Quitter",
        if app.muted { "muette" } else { "activée" }
    );
    frame.render_widget(
        Paragraph::new(help).alignment(Alignment::Center).block(
            Block::default()
                .borders(Borders::TOP)
                .border_style(Style::new().fg(Color::DarkGray)),
        ),
        chunks[2],
    );
}

fn main() -> io::Result<()> {
    let _restore_terminal = TerminalRestore;
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = ratatui::backend::CrosstermBackend::new(stdout);
    let mut terminal = ratatui::Terminal::new(backend)?;
    let mut app = App::new()?;

    loop {
        terminal.draw(|frame| ui(frame, &app))?;
        if event::poll(std::time::Duration::from_millis(100))?
            && let Event::Key(key) = event::read()?
            && key.kind == KeyEventKind::Press
        {
            if key.code == KeyCode::Esc
                || (key.code == KeyCode::Char('c')
                    && key
                        .modifiers
                        .contains(crossterm::event::KeyModifiers::CONTROL))
                || key.code == KeyCode::Char('q')
                || key.code == KeyCode::Char('Q')
            {
                break;
            }
            if app.revealed {
                match key.code {
                    KeyCode::Enter => app.advance(),
                    KeyCode::Char('l') | KeyCode::Char('L') => app.speak(),
                    KeyCode::Char('m') | KeyCode::Char('M') => {
                        app.muted = !app.muted;
                        app.feedback = if app.muted {
                            "Diction désactivée.".to_string()
                        } else {
                            "Diction activée.".to_string()
                        };
                    }
                    KeyCode::F(5) => app.restart(),
                    _ => {}
                }
            } else {
                match key.code {
                    KeyCode::Enter => app.submit_answer(),
                    KeyCode::Tab => app.focused_answer = (app.focused_answer + 1) % 2,
                    KeyCode::Backspace => {
                        app.answers[app.focused_answer].pop();
                    }
                    KeyCode::Char(' ') => app.reveal(),
                    KeyCode::Char(character)
                        if !key.modifiers.intersects(
                            crossterm::event::KeyModifiers::CONTROL
                                | crossterm::event::KeyModifiers::ALT,
                        ) =>
                    {
                        app.answers[app.focused_answer].push(character);
                        app.feedback.clear();
                    }
                    _ => {}
                }
            }
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::{Terminal, backend::TestBackend};

    fn app_with(verbs: &[Verb]) -> App {
        App {
            remaining: verbs.to_vec(),
            current: verbs.first().copied(),
            revealed: false,
            answers: [String::new(), String::new()],
            focused_answer: 0,
            completed: 0,
            session_total: verbs.len(),
            progress: initial_progress(),
            state_path: None,
            muted: true,
            feedback: String::new(),
        }
    }

    #[test]
    fn verb_catalog_is_complete_and_unique() {
        assert!(!VERBS.is_empty());
        for verb in VERBS {
            assert!(matches!(
                verb.category,
                "3 formes identiques"
                    | "2 formes identiques"
                    | "3 formes différentes"
                    | "Prétérit = Participe passé"
            ));
            assert!(!verb.french.is_empty());
            assert!(!verb.base.is_empty());
            assert!(!verb.preterite.is_empty());
            assert!(!verb.past_participle.is_empty());
        }
        assert_eq!(
            VERBS
                .iter()
                .map(|verb| verb.base)
                .collect::<std::collections::HashSet<_>>()
                .len(),
            VERBS.len()
        );
    }

    #[test]
    fn new_app_starts_with_all_verbs_and_is_muted() {
        let app = app_with(VERBS);
        assert_eq!(app.remaining.len(), VERBS.len());
        assert!(app.current.is_some());
        assert_eq!(app.completed, 0);
        assert!(!app.revealed);
        assert!(app.muted);
        assert!(app.feedback.is_empty());
    }

    #[test]
    fn reveal_only_changes_an_unrevealed_card() {
        let mut app = app_with(&VERBS[..1]);
        app.reveal();
        assert!(app.revealed);
        assert!(app.feedback.contains("sans réponse"));
        app.reveal();
        assert!(app.revealed);
    }

    #[test]
    fn reveal_does_nothing_without_a_current_verb() {
        let mut app = app_with(&[]);
        app.reveal();
        assert!(!app.revealed);
    }

    #[test]
    fn form_comparison_accepts_case_and_slash_variants() {
        assert!(matches_form("WAS", "was / were"));
        assert!(matches_form(" dreamed ", "dreamt / dreamed"));
        assert!(!matches_form("dream", "dreamt / dreamed"));
    }

    #[test]
    fn correct_reviews_increase_the_spacing_interval() {
        let mut progress = Progress::default();
        apply_review(&mut progress, true, 100);
        assert_eq!(progress.streak, 1);
        assert_eq!(progress.interval_seconds, 24 * 60 * 60);
        assert_eq!(progress.due_at, 100 + 24 * 60 * 60);

        let due_at = progress.due_at;
        apply_review(&mut progress, true, due_at);
        assert_eq!(progress.streak, 2);
        assert_eq!(progress.interval_seconds, 3 * 24 * 60 * 60);
    }

    #[test]
    fn incorrect_reviews_reset_the_streak_and_schedule_a_short_retry() {
        let mut progress = Progress {
            streak: 4,
            interval_seconds: 14 * 24 * 60 * 60,
            due_at: 0,
        };
        apply_review(&mut progress, false, 100);
        assert_eq!(progress.streak, 0);
        assert_eq!(progress.interval_seconds, 10 * 60);
        assert_eq!(progress.due_at, 100 + 10 * 60);
    }

    #[test]
    fn progress_is_saved_and_loaded_for_the_whole_catalog() {
        let path = std::env::temp_dir().join(format!(
            "anglais-progress-test-{}-{}.tsv",
            std::process::id(),
            unix_time_seconds()
        ));
        let mut progress = initial_progress();
        progress.insert(
            "cost",
            Progress {
                streak: 3,
                interval_seconds: 7 * 24 * 60 * 60,
                due_at: 1234,
            },
        );

        save_progress(&path, &progress).unwrap();
        let loaded = load_progress(&path).unwrap();
        assert_eq!(loaded, progress);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn malformed_progress_is_reported() {
        let path = std::env::temp_dir().join(format!(
            "anglais-progress-invalid-{}-{}.tsv",
            std::process::id(),
            unix_time_seconds()
        ));
        std::fs::write(&path, "invalid header\n").unwrap();
        let error = load_progress(&path).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn progress_write_failures_are_shown_in_feedback() {
        let blocker = std::env::temp_dir().join(format!(
            "anglais-progress-blocker-{}-{}",
            std::process::id(),
            unix_time_seconds()
        ));
        std::fs::write(&blocker, "not a directory").unwrap();
        let mut app = app_with(&VERBS[..1]);
        app.state_path = Some(blocker.join("progress.tsv"));
        app.answers = ["cost".to_string(), "cost".to_string()];
        app.submit_answer();
        assert!(app.feedback.contains("Erreur de sauvegarde"));
        std::fs::remove_file(blocker).unwrap();
    }

    #[test]
    fn submit_requires_both_forms() {
        let mut app = app_with(&VERBS[..1]);
        app.answers[0] = "cost".to_string();
        app.submit_answer();
        assert!(!app.revealed);
        assert!(app.feedback.contains("deux formes"));
    }

    #[test]
    fn submit_reveals_correct_answers() {
        let mut app = app_with(&VERBS[..1]);
        app.answers = ["cost".to_string(), "COST".to_string()];
        app.submit_answer();
        assert!(app.revealed);
        assert!(app.feedback.contains("Bonne réponse"));
    }

    #[test]
    fn submit_reveals_incorrect_answers() {
        let mut app = app_with(&VERBS[..1]);
        app.answers = ["wrong".to_string(), "wrong".to_string()];
        app.submit_answer();
        assert!(app.revealed);
        assert!(app.feedback.contains("À revoir"));
    }

    #[test]
    fn advance_requires_a_revealed_answer_and_resets_inputs() {
        let mut app = app_with(&VERBS[..2]);
        app.answers = ["cut".to_string(), "cut".to_string()];
        app.advance();
        assert_eq!(app.remaining.len(), 2);
        app.submit_answer();
        app.advance();
        assert_eq!(app.remaining.len(), 1);
        assert_eq!(app.completed, 1);
        assert!(!app.revealed);
        assert_eq!(app.answers, ["".to_string(), "".to_string()]);
    }

    #[test]
    fn advance_finishes_after_the_last_card() {
        let mut app = app_with(&VERBS[..1]);
        app.reveal();
        app.advance();
        assert!(app.remaining.is_empty());
        assert!(app.current.is_none());
        assert_eq!(app.completed, 1);
    }

    #[test]
    fn restart_restores_the_full_session() {
        let mut app = app_with(&VERBS[..1]);
        app.completed = 12;
        app.revealed = true;
        app.feedback = "ancien message".to_string();
        app.restart();
        assert_eq!(app.remaining.len(), VERBS.len());
        assert_eq!(app.completed, 0);
        assert!(!app.revealed);
        assert!(app.current.is_some());
        assert_eq!(app.answers, ["".to_string(), "".to_string()]);
        assert_eq!(app.feedback, "Nouvelle session démarrée !");
    }

    #[test]
    fn mute_toggle_is_reversible() {
        let mut app = app_with(&VERBS[..1]);
        assert!(app.muted);
        app.muted = !app.muted;
        assert!(!app.muted);
        app.muted = !app.muted;
        assert!(app.muted);
    }

    #[test]
    fn speech_text_replaces_slashes_and_adds_period() {
        let verb = Verb {
            french: "test",
            base: "be / become",
            preterite: "was/were",
            past_participle: "been",
            category: "test",
        };
        assert_eq!(speech_text(verb), "be or become, was or were, been.");
    }

    #[test]
    fn ui_displays_masked_card_and_completion_screen() {
        let mut terminal = Terminal::new(TestBackend::new(100, 30)).unwrap();
        let app = app_with(&VERBS[..1]);
        terminal.draw(|frame| ui(frame, &app)).unwrap();
        let content = terminal.backend_mut().buffer().content();
        let rendered = content.iter().map(|cell| cell.symbol()).collect::<String>();
        assert!(rendered.contains("Prétérit"));

        let mut completed = app_with(&VERBS[..1]);
        completed.reveal();
        terminal.draw(|frame| ui(frame, &completed)).unwrap();
        let content = terminal.backend_mut().buffer().content();
        let rendered = content.iter().map(|cell| cell.symbol()).collect::<String>();
        assert!(rendered.contains("cost"));

        completed.advance();
        terminal.draw(|frame| ui(frame, &completed)).unwrap();
        let content = terminal.backend_mut().buffer().content();
        let rendered = content.iter().map(|cell| cell.symbol()).collect::<String>();
        assert!(rendered.contains("ont été révisés"));
    }
}
