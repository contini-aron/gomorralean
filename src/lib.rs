//! GomorraLean: Lean 4 made uagliò.
//!
//! Transpiler puramente lessicale, nello spirito di GomorraSQL: ogni parola
//! chiave, tattica o simbolo di Lean ha la sua frase napoletana. Commenti
//! (`--`, `/- -/`) e stringhe passano intatti. Il match è sempre il più lungo
//! possibile e rispetta i confini di parola, quindi `rwa` non diventa
//! `cagna` + `a`, e `hat` o `h.at` non vengono toccati.
//!
//! La traduzione è biettiva:
//! - `.lean -> .glean -> .lean` restituisce sempre il file originale, byte per byte;
//! - `.glean -> .lean -> .glean` pure, e un `.glean` che non tornerebbe
//!   identico viene rifiutato con `CaggiaFa`.
//!
//! Per riuscirci servono due segni:
//! - `‿` (la colla): un simbolo attaccato a una parola, come `¬p`, diventa
//!   `nun è overo ca‿p`. Senza colla verrebbe `nun è overo cap`, e con uno
//!   spazio non si distinguerebbe più da `¬ p`.
//! - `§` (lo scappamento): un identificatore Lean che si legge come
//!   napulitano, per esempio una variabile che si chiama `trase`, diventa
//!   `§trase`, così non torna indietro come `intro`. Un `§` vero del
//!   sorgente Lean si scrive `§§`.

use std::{collections::HashSet, fmt, ops::Range};

/// (Lean, Napulitano). L'ordine non conta: si prova sempre prima il match
/// più lungo.
pub const VOCABOLARIO: &[(&str, &str)] = &[
    // comandi
    ("import", "fa' venì"),
    ("def", "stabbilimm"),
    ("theorem", "giur' 'ncopp' a mammà"),
    ("lemma", "giur' 'ncopp' 'a zia"),
    ("example", "pe' ffà n'esempio"),
    ("by", "e mo' vide"),
    ("fun", "chillo ca"),
    ("let", "mettimm ca"),
    ("have", "tenimm"),
    ("show", "fa' vedè"),
    // tattiche
    ("intro", "trase"),
    ("obtain", "acchiappa"),
    ("constructor", "spartimm"),
    ("exact", "t'o dongo"),
    ("apply", "nzipp"),
    ("rwa", "cagna e chiur"),
    ("rw", "cagna"),
    ("at", "ncopp'a"),
    ("simp", "aggiusta tutto"),
    ("exfalso", "è tutto fauzo"),
    ("sorry", "scusate 'o disturbo"),
    // tipi e costanti
    ("Type", "Robba"),
    ("Prop", "Fatto"),
    ("Set", "Mucchio"),
    ("True", "Overo"),
    ("False", "Fauzo"),
    // simboli
    (":=", "vo' dicere"),
    ("=>", "addiventa"),
    ("¬", "nun è overo ca"),
    ("∀", "pe' ogne"),
    ("∃", "ce stà"),
    ("∉", "nun sta 'int'a"),
    ("∈", "sta 'int'a"),
    ("↔", "è 'a stessa cosa 'e"),
    ("→", "porta a"),
    ("∧", "e pure"),
    ("∨", "o si no"),
];

/// Attacca un simbolo tradotto alla parola vicina.
pub const COLLA: char = '‿';
/// Davanti a una parola: "questa è Lean, nun 'a traducere".
pub const SCAPPA: char = '§';

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verso {
    /// `.glean` -> `.lean`
    ALean,
    /// `.lean` -> `.glean`
    ANapule,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Guaio {
    /// In un file `.glean` hai scritto Lean crudo.
    LeanCrudo { lean: String, napule: String },
    /// Il `.glean` non è nella forma canonica: tornando indietro cambierebbe.
    NunTorna { scritto: String, atteso: String },
    /// Il sorgente Lean non si riesce a tradurre senza ambiguità (non dovrebbe
    /// mai succedere: se succede è un bug).
    Ambiguo,
}

/// Omaggio a `CaggiaFaException`.
#[derive(Debug, PartialEq, Eq)]
pub struct CaggiaFa {
    pub riga: usize,
    pub guaio: Guaio,
}

impl fmt::Display for CaggiaFa {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.guaio {
            Guaio::LeanCrudo { lean, napule } => write!(
                f,
                "Caggia fà?! Riga {}: '{}' è robba 'e Lean. Cca se parla napulitano: scrive \"{}\".",
                self.riga, lean, napule
            ),
            Guaio::NunTorna { scritto, atteso } => write!(
                f,
                "Caggia fà?! Riga {}: accussì nun se torna arreto.\n  scritto: {}\n  scrive:  {}",
                self.riga, scritto, atteso
            ),
            Guaio::Ambiguo => write!(
                f,
                "Caggia fà?! Riga {}: nun riesco a traducere senza perdere robba (è nu bug, faccelo sapé).",
                self.riga
            ),
        }
    }
}

impl std::error::Error for CaggiaFa {}

pub fn traduci(src: &str, verso: Verso) -> Result<String, CaggiaFa> {
    match verso {
        Verso::ANapule => a_napule(src),
        Verso::ALean => {
            let lean = leggi_napule(src)?.lean;
            let torna = a_napule(&lean)?;
            if torna != src {
                let riga = riga_della_differenza(src, &torna);
                return Err(CaggiaFa {
                    riga,
                    guaio: Guaio::NunTorna {
                        scritto: src.lines().nth(riga - 1).unwrap_or("").to_string(),
                        atteso: torna.lines().nth(riga - 1).unwrap_or("").to_string(),
                    },
                });
            }
            Ok(lean)
        }
    }
}

// ---------------------------------------------------------------------------
// Lean -> Napule
// ---------------------------------------------------------------------------

enum Tok {
    /// Commenti e stringhe: passano così come sono.
    Intatto(String),
    /// Altro testo Lean che non è parola (spazi, punteggiatura, ...).
    Testo(String),
    /// Parola Lean non tradotta, eventualmente da scappare con `§`.
    Parola { testo: String, scappata: bool },
    /// Indice in `VOCABOLARIO`.
    Frase(usize),
}

fn a_napule(src: &str) -> Result<String, CaggiaFa> {
    let mut toks = tokenizza_lean(src);
    // Si rende, si rilegge, e ogni frase napoletana che spunta da sola da
    // parole Lean (es. una variabile `trase`) si scappa. Ogni giro scappa
    // almeno una parola in più, quindi finisce.
    loop {
        let (out, pos) = rendi(&toks);
        let lettura = leggi_napule(&out);
        if let Ok(l) = &lettura {
            if l.lean == src {
                return Ok(out);
            }
        }
        let mut cambiato = false;
        if let Ok(l) = &lettura {
            let attese: HashSet<(usize, usize, usize)> = toks
                .iter()
                .zip(&pos)
                .filter_map(|(t, r)| match t {
                    Tok::Frase(idx) => Some((r.start, r.end, *idx)),
                    _ => None,
                })
                .collect();
            for (r, idx) in &l.frasi {
                if attese.contains(&(r.start, r.end, *idx)) {
                    continue;
                }
                let colpevole = toks.iter().zip(&pos).position(|(t, p)| {
                    matches!(t, Tok::Parola { scappata: false, .. }) && p.start < r.end && r.start < p.end
                });
                if let Some(k) = colpevole {
                    if let Tok::Parola { scappata, .. } = &mut toks[k] {
                        *scappata = true;
                        cambiato = true;
                    }
                }
            }
        }
        if !cambiato {
            let riga = match &lettura {
                Ok(l) => riga_della_differenza(src, &l.lean),
                Err(e) => e.riga,
            };
            return Err(CaggiaFa { riga, guaio: Guaio::Ambiguo });
        }
    }
}

fn tokenizza_lean(src: &str) -> Vec<Tok> {
    let mut ordine: Vec<usize> = (0..VOCABOLARIO.len()).collect();
    ordine.sort_by_key(|&k| std::cmp::Reverse(VOCABOLARIO[k].0.chars().count()));

    let mut toks = Vec::new();
    let mut i = 0;
    while i < src.len() {
        if let Some(fine) = fine_passthrough(src, i) {
            toks.push(Tok::Intatto(src[i..fine].to_string()));
            i = fine;
            continue;
        }
        let trovata = ordine.iter().find_map(|&k| {
            let pat = VOCABOLARIO[k].0;
            src[i..]
                .starts_with(pat)
                .then_some(i + pat.len())
                .filter(|&fine| confini_ok(src, i, fine, pat))
                .map(|fine| (k, fine))
        });
        if let Some((k, fine)) = trovata {
            toks.push(Tok::Frase(k));
            i = fine;
            continue;
        }
        let c = src[i..].chars().next().unwrap();
        if wordy(c) {
            let fine = fine_parola(src, i);
            toks.push(Tok::Parola { testo: src[i..fine].to_string(), scappata: false });
            i = fine;
        } else {
            match toks.last_mut() {
                Some(Tok::Testo(s)) => s.push(c),
                _ => toks.push(Tok::Testo(c.to_string())),
            }
            i += c.len_utf8();
        }
    }
    toks
}

/// Rende i token in napulitano. Restituisce anche, per ogni token, il pezzo
/// di uscita che occupa (colla compresa).
fn rendi(toks: &[Tok]) -> (String, Vec<Range<usize>>) {
    let mut out = String::new();
    let mut pos = Vec::with_capacity(toks.len());
    let mut colla_pendente = false;
    for (k, t) in toks.iter().enumerate() {
        let inizio = out.len();
        let mut colla_dopo = false;
        match t {
            Tok::Intatto(s) => out.push_str(s),
            Tok::Testo(s) => {
                for c in s.chars() {
                    out.push(c);
                    if c == SCAPPA {
                        out.push(c);
                    }
                }
            }
            Tok::Parola { testo, scappata } => {
                if *scappata {
                    out.push(SCAPPA);
                }
                out.push_str(testo);
            }
            Tok::Frase(idx) => {
                let (lean, napule) = VOCABOLARIO[*idx];
                if simbolo(lean) {
                    let prima = out.chars().next_back();
                    if !colla_pendente && prima.is_some_and(|c| wordy(c) || c == '.' || c == COLLA) {
                        out.push(COLLA);
                    }
                    out.push_str(napule);
                    colla_dopo = match toks.get(k + 1) {
                        Some(Tok::Frase(_)) => true,
                        Some(Tok::Parola { scappata, .. }) => !scappata,
                        Some(Tok::Testo(s) | Tok::Intatto(s)) => {
                            s.chars().next().is_some_and(|c| wordy(c) || c == COLLA)
                        }
                        None => false,
                    };
                    if colla_dopo {
                        out.push(COLLA);
                    }
                } else {
                    out.push_str(napule);
                }
            }
        }
        colla_pendente = colla_dopo;
        pos.push(inizio..out.len());
    }
    (out, pos)
}

// ---------------------------------------------------------------------------
// Napule -> Lean
// ---------------------------------------------------------------------------

struct Lettura {
    lean: String,
    /// Le frasi riconosciute: pezzo di sorgente (colla compresa) e indice nel
    /// vocabolario.
    frasi: Vec<(Range<usize>, usize)>,
}

struct Regola {
    pattern: &'static str,
    idx: usize,
    vietata: bool,
}

fn leggi_napule(src: &str) -> Result<Lettura, CaggiaFa> {
    let mut regole: Vec<Regola> = Vec::new();
    for (idx, &(lean, napule)) in VOCABOLARIO.iter().enumerate() {
        regole.push(Regola { pattern: napule, idx, vietata: false });
        regole.push(Regola { pattern: lean, idx, vietata: true });
    }
    regole.sort_by_key(|r| std::cmp::Reverse(r.pattern.chars().count()));

    let riga = |i: usize| src[..i].matches('\n').count() + 1;
    let colla_dopo = |fine: usize| {
        if src[fine..].starts_with(COLLA) {
            fine + COLLA.len_utf8()
        } else {
            fine
        }
    };

    let mut out = String::with_capacity(src.len());
    let mut frasi = Vec::new();
    let mut i = 0;
    while i < src.len() {
        let rest = &src[i..];
        if let Some(fine) = fine_passthrough(src, i) {
            out.push_str(&src[i..fine]);
            i = fine;
            continue;
        }

        if rest.starts_with(SCAPPA) {
            let j = i + SCAPPA.len_utf8();
            if src[j..].starts_with(SCAPPA) {
                out.push(SCAPPA);
                i = j + SCAPPA.len_utf8();
            } else if src[j..].chars().next().is_some_and(wordy) {
                let fine = fine_parola(src, j);
                out.push_str(&src[j..fine]);
                i = fine;
            } else {
                out.push(SCAPPA);
                i = j;
            }
            continue;
        }

        // Colla davanti a un simbolo: `x‿sta 'int'a`.
        if rest.starts_with(COLLA) {
            let j = i + COLLA.len_utf8();
            let trovata = regole.iter().filter(|r| !r.vietata && simbolo(VOCABOLARIO[r.idx].0)).find_map(|r| {
                match_at(src, j, r.pattern)
                    .filter(|&fine| confini_ok(src, j, fine, r.pattern))
                    .map(|fine| (r, fine))
            });
            if let Some((r, fine)) = trovata {
                let fine = colla_dopo(fine);
                out.push_str(VOCABOLARIO[r.idx].0);
                frasi.push((i..fine, r.idx));
                i = fine;
                continue;
            }
        }

        let trovata = regole.iter().find_map(|r| {
            match_at(src, i, r.pattern)
                .filter(|&fine| confini_ok(src, i, fine, r.pattern))
                .map(|fine| (r, fine))
        });
        if let Some((r, fine)) = trovata {
            let (lean, napule) = VOCABOLARIO[r.idx];
            if r.vietata {
                return Err(CaggiaFa {
                    riga: riga(i),
                    guaio: Guaio::LeanCrudo { lean: lean.to_string(), napule: napule.to_string() },
                });
            }
            let fine = if simbolo(lean) { colla_dopo(fine) } else { fine };
            out.push_str(lean);
            frasi.push((i..fine, r.idx));
            i = fine;
            continue;
        }

        let c = rest.chars().next().unwrap();
        out.push(c);
        i += c.len_utf8();
    }
    Ok(Lettura { lean: out, frasi })
}

// ---------------------------------------------------------------------------
// Utilità
// ---------------------------------------------------------------------------

fn wordy(c: char) -> bool {
    c.is_alphanumeric() || c == '_' || c == '\''
}

fn primo_wordy(s: &str) -> bool {
    s.chars().next().is_some_and(wordy)
}

/// Una voce del vocabolario il cui lato Lean è un simbolo (`→`, `:=`, ...).
fn simbolo(lean: &str) -> bool {
    !primo_wordy(lean)
}

fn fine_parola(src: &str, i: usize) -> usize {
    src[i..].char_indices().find(|&(_, c)| !wordy(c)).map_or(src.len(), |(k, _)| i + k)
}

fn fine_passthrough(src: &str, i: usize) -> Option<usize> {
    let rest = &src[i..];
    if rest.starts_with("--") {
        Some(rest.find('\n').map_or(src.len(), |k| i + k))
    } else if rest.starts_with("/-") {
        Some(fine_commento(src, i))
    } else if rest.starts_with('"') {
        Some(fine_stringa(src, i))
    } else {
        None
    }
}

fn riga_della_differenza(a: &str, b: &str) -> usize {
    let k = a.bytes().zip(b.bytes()).take_while(|(x, y)| x == y).count();
    let k = (0..=k).rev().find(|&k| a.is_char_boundary(k)).unwrap_or(0);
    a[..k].matches('\n').count() + 1
}

/// Uno spazio nel pattern accetta uno o più spazi/tab nel sorgente. (Solo
/// la forma con uno spazio è canonica: le altre vengono rifiutate dal
/// controllo di andata e ritorno, con un messaggio che dice come scrivere.)
fn match_at(src: &str, i: usize, pattern: &str) -> Option<usize> {
    let mut s = src[i..].char_indices().peekable();
    let mut fine = 0;
    for pc in pattern.chars() {
        if pc == ' ' {
            let mut visti = 0;
            while let Some(&(j, c)) = s.peek() {
                if c != ' ' && c != '\t' {
                    break;
                }
                s.next();
                visti += 1;
                fine = j + c.len_utf8();
            }
            if visti == 0 {
                return None;
            }
        } else {
            match s.next() {
                Some((j, c)) if c == pc => fine = j + c.len_utf8(),
                _ => return None,
            }
        }
    }
    Some(i + fine)
}

fn confini_ok(src: &str, inizio: usize, fine: usize, pattern: &str) -> bool {
    if primo_wordy(pattern) {
        if let Some(p) = src[..inizio].chars().next_back() {
            if wordy(p) || p == '.' {
                return false;
            }
        }
    }
    if pattern.chars().next_back().is_some_and(wordy) {
        if let Some(n) = src[fine..].chars().next() {
            if wordy(n) {
                return false;
            }
        }
    }
    true
}

/// Commenti a blocco di Lean, annidati.
fn fine_commento(src: &str, i: usize) -> usize {
    let mut profondita = 0usize;
    let mut j = i;
    while j < src.len() {
        let rest = &src[j..];
        if rest.starts_with("/-") {
            profondita += 1;
            j += 2;
        } else if rest.starts_with("-/") {
            profondita -= 1;
            j += 2;
            if profondita == 0 {
                return j;
            }
        } else {
            j += rest.chars().next().map_or(1, char::len_utf8);
        }
    }
    src.len()
}

fn fine_stringa(src: &str, i: usize) -> usize {
    let mut escape = false;
    for (k, c) in src[i + 1..].char_indices() {
        if escape {
            escape = false;
        } else if c == '\\' {
            escape = true;
        } else if c == '"' {
            return i + 1 + k + 1;
        }
    }
    src.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    const CANTOR_GLEAN: &str = include_str!("../examples/cantor.glean");
    const CANTOR_LEAN: &str = include_str!("../examples/cantor.lean");

    fn n(s: &str) -> String {
        traduci(s, Verso::ANapule).unwrap()
    }
    fn l(s: &str) -> String {
        traduci(s, Verso::ALean).unwrap()
    }
    fn andata_e_ritorno(lean: &str) {
        let g = n(lean);
        assert_eq!(l(&g), lean, "lean -> glean -> lean, glean = {g:?}");
    }

    #[test]
    fn cantor_glean_diventa_cantor_lean() {
        assert_eq!(l(CANTOR_GLEAN), CANTOR_LEAN);
    }

    #[test]
    fn cantor_lean_torna_napulitano() {
        assert_eq!(n(CANTOR_LEAN), CANTOR_GLEAN);
    }

    #[test]
    fn rwa_vince_su_rw() {
        assert_eq!(n("rwa [h] at x"), "cagna e chiur [h] ncopp'a x");
        assert_eq!(l("cagna e chiur [h] ncopp'a x"), "rwa [h] at x");
    }

    #[test]
    fn non_tocca_dentro_gli_identificatori() {
        let src = "hat byte h.at intro2 Settled";
        assert_eq!(n(src), src);
    }

    #[test]
    fn commenti_e_stringhe_passano_intatti() {
        let src = "-- theorem by\n/- def /- fun -/ -/ \"intro → x\"";
        assert_eq!(n(src), src);
        assert_eq!(l(src), src);
    }

    #[test]
    fn simboli_attaccati_prendono_la_colla() {
        assert_eq!(n("¬p"), "nun è overo ca‿p");
        assert_eq!(n("¬ p"), "nun è overo ca p");
        assert_eq!(n("x:=1"), "x‿vo' dicere‿1");
        assert_eq!(n("(¬p)"), "(nun è overo ca‿p)");
        assert_eq!(n("¬¬p"), "nun è overo ca‿nun è overo ca‿p");
        for s in ["¬p", "¬ p", "x:=1", "x := 1", "(¬p)", "¬¬p", "¬(p)", ":=by", "x‿¬", "¬‿x"] {
            andata_e_ritorno(s);
        }
    }

    #[test]
    fn identificatori_napulitani_se_scappano() {
        assert_eq!(n("intro trase"), "trase §trase");
        assert_eq!(n("x : Mucchio"), "x : §Mucchio");
        assert_eq!(n("nun ∈ s"), "§nun sta 'int'a s");
        assert_eq!(n("e pure"), "§e pure");
        assert_eq!(n("rw e chiur"), "cagna §e chiur");
        assert_eq!(n("a § b"), "a §§ b");
        for s in ["intro trase", "x : Mucchio", "nun ∈ s", "e pure", "rw e chiur", "a § b", "§trase", "«Set»"] {
            andata_e_ritorno(s);
        }
    }

    #[test]
    fn glean_non_canonico_e_caggia_fa() {
        let err = traduci("cagna  e chiur [h]", Verso::ALean).unwrap_err();
        assert_eq!(
            err,
            CaggiaFa {
                riga: 1,
                guaio: Guaio::NunTorna {
                    scritto: "cagna  e chiur [h]".into(),
                    atteso: "cagna e chiur [h]".into(),
                },
            }
        );
        assert!(traduci("§x", Verso::ALean).is_err());
    }

    #[test]
    fn lean_crudo_in_un_glean_e_caggia_fa() {
        let err = traduci("stabbilimm x vo' dicere 1\ntheorem y", Verso::ALean).unwrap_err();
        assert_eq!(
            err,
            CaggiaFa {
                riga: 2,
                guaio: Guaio::LeanCrudo { lean: "theorem".into(), napule: "giur' 'ncopp' a mammà".into() },
            }
        );
    }

    /// Generatore pseudo-casuale senza dipendenze.
    struct Lcg(u64);
    impl Lcg {
        fn next(&mut self, n: usize) -> usize {
            self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            ((self.0 >> 33) as usize) % n
        }
    }

    const PEZZI: &[&str] = &[
        "theorem", "by", "rw", "rwa", "at", "intro", "Set", "¬", "→", ":=", "=>", "∈", "∉", "↔", "∧",
        "trase", "cagna", "e", "chiur", "pure", "nun", "porta", "a", "mammà", "Mucchio", "sta", "'int'a",
        "ca", "vo'", "dicere", "overo", "è", "x", "h", ".", " ", "  ", "\t", "\n", "(", ")", "«", "»",
        "§", "‿", "-", "--", "/-", "-/", "\"", "'", "_", "1", "giur'", "'ncopp'",
    ];

    fn casuale(r: &mut Lcg) -> String {
        (0..r.next(14)).map(|_| PEZZI[r.next(PEZZI.len())]).collect()
    }

    #[test]
    fn lean_glean_lean_e_sempre_identita() {
        let mut r = Lcg(42);
        for _ in 0..50_000 {
            let lean = casuale(&mut r);
            let g = traduci(&lean, Verso::ANapule).unwrap_or_else(|e| panic!("{lean:?}: {e}"));
            assert_eq!(traduci(&g, Verso::ALean).as_deref(), Ok(lean.as_str()), "glean = {g:?}");
        }
    }

    #[test]
    fn glean_lean_glean_e_sempre_identita() {
        let mut r = Lcg(7);
        let mut accettati = 0;
        for _ in 0..50_000 {
            let g = casuale(&mut r);
            if let Ok(lean) = traduci(&g, Verso::ALean) {
                accettati += 1;
                assert_eq!(traduci(&lean, Verso::ANapule).as_deref(), Ok(g.as_str()), "lean = {lean:?}");
            }
        }
        assert!(accettati > 1000);
    }
}
