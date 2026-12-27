//! Moteur Zonos 3 : un `zonos3-server` local, lance a la demande sur un port libre, qui sert l'HTTP sur 127.0.0.1.
//! Chaque morceau est genere en plusieurs candidats (graines differentes) ; Whisper relit chacun et on garde celui qui
//! a le moins d'erreurs de mots (puis le premier a zero erreur arrete la recherche).
use crate::{e, R};
use serde_json::{json, Value};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    time::{Duration, Instant},
};

/// Port libre choisi par le systeme : un autre programme ne peut pas se faire passer pour notre serveur sur un port connu
/// d'avance. (Entre le choix et le lancement, un autre processus pourrait le prendre : le serveur enfant le detecte,
/// il s'arrete et `Server::start` le signale.)
pub(crate) fn free_port() -> R<u16> {
    let l = std::net::TcpListener::bind("127.0.0.1:0").map_err(e)?;
    Ok(l.local_addr().map_err(e)?.port())
}

/// Reglages lus dans la base (Parametres > Zonos 3).
#[derive(Clone, Debug)]
pub struct Config {
    pub passes: u32,      // candidats maximum par morceau (1 = pas de verification)
    pub reference: bool,  // clonage par audio de reference (plus lourd) au lieu de l'empreinte de voix
    pub expressive: bool, // hesitations + ton conversationnel
}

impl Default for Config {
    fn default() -> Self {
        Config { passes: 4, reference: false, expressive: true }
    }
}

/// Dossier du moteur : variable VOICECLONE_ZONOS, sinon `zonos` a cote du programme.
pub fn home() -> Option<PathBuf> {
    let d = std::env::var("VOICECLONE_ZONOS").map(PathBuf::from).ok().or_else(|| std::env::current_exe().ok()?.parent().map(|p| p.join("zonos")))?;
    d.join("zonos3-server.exe").is_file().then_some(d)
}

pub struct Server {
    child: Child,
    port: u16,
    ids: HashMap<String, String>, // signature de voix -> identifiant d'empreinte du serveur
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn url(port: u16, path: &str) -> String {
    format!("http://127.0.0.1:{port}{path}")
}

fn post(port: u16, path: &str, body: &Value, secs: u64) -> R<Vec<u8>> {
    let r = ureq::AgentBuilder::new().timeout(Duration::from_secs(secs)).build().post(&url(port, path)).set("X-TTS-Session-ID", "voiceclone").set("Content-Type", "application/json").send_string(&body.to_string());
    match r {
        Ok(resp) => {
            let mut v = vec![];
            std::io::Read::read_to_end(&mut resp.into_reader(), &mut v).map_err(e)?;
            Ok(v)
        }
        Err(ureq::Error::Status(code, resp)) => Err(format!("Zonos HTTP {code}: {}", resp.into_string().unwrap_or_default().chars().take(300).collect::<String>())),
        Err(x) => Err(format!("Zonos : {x}")),
    }
}

pub(crate) fn b64(data: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut s = String::with_capacity(data.len() * 4 / 3 + 4);
    for c in data.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for i in 0..4 {
            s.push(if i <= c.len() { T[(n >> (18 - 6 * i) & 63) as usize] as char } else { '=' });
        }
    }
    s
}

/// Reechantillonne par sinc fenetre (Hann), `from` Hz -> `to` Hz.
pub fn resample(pcm: &[f32], from: u32, to: u32) -> Vec<f32> {
    if from == to {
        return pcm.to_vec();
    }
    let ratio = from as f64 / to as f64; // pas d'entree par echantillon de sortie
    let fc = (0.5 / ratio.max(1.0)) * 0.95; // coupure normalisee a l'entree
    let half = (16.0 * ratio.max(1.0)).ceil() as isize;
    let n_out = (pcm.len() as f64 / ratio) as usize;
    (0..n_out)
        .map(|n| {
            let t = n as f64 * ratio;
            let c = t.floor() as isize;
            let mut acc = 0.0f64;
            for k in (c - half + 1)..=(c + half) {
                if k < 0 || k as usize >= pcm.len() {
                    continue;
                }
                let x = k as f64 - t;
                let sinc = if x.abs() < 1e-9 { 2.0 * fc } else { (2.0 * std::f64::consts::PI * fc * x).sin() / (std::f64::consts::PI * x) };
                let w = 0.5 + 0.5 * (std::f64::consts::PI * x / half as f64).cos();
                acc += pcm[k as usize] as f64 * sinc * w;
            }
            acc as f32
        })
        .collect()
}

fn words(s: &str) -> Vec<String> {
    s.to_lowercase().replace('’', "'").chars().map(|c| if c.is_alphanumeric() || c == '\'' { c } else { ' ' }).collect::<String>().split_whitespace().map(String::from).collect()
}

/// Taux d'erreur de mots (distance d'edition / mots attendus).
pub fn wer(expected: &str, heard: &str) -> f64 {
    let (a, b) = (words(expected), words(heard));
    if a.is_empty() {
        return 0.0;
    }
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    for (i, wa) in a.iter().enumerate() {
        let mut cur = vec![i + 1];
        for (j, wb) in b.iter().enumerate() {
            cur.push((prev[j] + usize::from(wa != wb)).min(prev[j + 1] + 1).min(cur[j] + 1));
        }
        prev = cur;
    }
    prev[b.len()] as f64 / a.len() as f64
}

pub(crate) fn supports(code: &str) -> bool {
    matches!(code, "en" | "fr" | "de" | "es" | "it" | "pt")
}

fn language(code: &str) -> &'static str {
    match code {
        "fr" => "fr_fr", "de" => "de_de", "es" => "es_es", "it" => "it_it", "pt" => "pt_pt", _ => "en_us",
    }
}

impl Server {
    /// Lance le serveur (ou echoue avec un message clair) et attend qu'il reponde.
    pub fn start(home: &Path, gguf: &Path, log: &Path) -> R<Server> {
        let model = gguf.join("backbone-ptq.gguf");
        if !model.is_file() {
            return Err(tr!("modèle Zonos introuvable : {}", "Zonos model not found: {}", model.display()));
        }
        // Le serveur lance ffmpeg.exe pour lire l'audio de reference : le dire clairement plutot que d'echouer plus tard en HTTP 400.
        let data = crate::data_dir().ok();
        if !data.as_deref().is_some_and(crate::components::has_ffmpeg) {
            return Err(tr!("ffmpeg est requis par Zonos : installez-le dans Paramètres > Composants et outils", "Zonos needs ffmpeg: install it in Settings > Components and tools"));
        }
        let logf = std::fs::File::create(log).map_err(e)?;
        let port = free_port()?;
        let mut cmd = Command::new(home.join("zonos3-server.exe"));
        cmd.current_dir(home).arg(&model).args(["--gpu", "--port", &port.to_string()]).stdout(Stdio::from(logf.try_clone().map_err(e)?)).stderr(Stdio::from(logf)).stdin(Stdio::null());
        if let Some(dir) = data.as_deref().map(crate::components::ffmpeg_dir).filter(|d| d.join("ffmpeg.exe").is_file()) {
            let mut paths = vec![dir];
            paths.extend(std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()));
            if let Ok(joined) = std::env::join_paths(paths) {
                cmd.env("PATH", joined);
            }
        }
        #[cfg(windows)]
        std::os::windows::process::CommandExt::creation_flags(&mut cmd, 0x0800_0000);
        let child = cmd.spawn().map_err(|x| tr!("impossible de lancer zonos3-server : {}", "cannot start zonos3-server: {}", x))?;
        crate::jobs::adopt(&child);
        let mut s = Server { child, port, ids: HashMap::new() };
        let t0 = Instant::now();
        loop {
            // D'abord notre enfant : s'il est mort, la reponse eventuelle du port ne vient pas de lui.
            if let Some(st) = s.child.try_wait().map_err(e)? {
                return Err(tr!("zonos3-server s'est arrêté ({}) : mémoire vidéo insuffisante ou pilote Vulkan absent ? Voir {}", "zonos3-server stopped ({}): not enough video memory or no Vulkan driver? See {}", st, log.display()));
            }
            if ureq::get(&url(port, "/v2/capabilities")).timeout(Duration::from_secs(2)).call().is_ok() {
                return Ok(s);
            }
            if t0.elapsed() > Duration::from_secs(180) {
                return Err(tr!("zonos3-server ne répond pas (180 s)", "zonos3-server does not answer (180 s)"));
            }
            std::thread::sleep(Duration::from_millis(300));
        }
    }

    /// Le processus tourne et repond : juste apres un arret brutal, `try_wait` peut encore voir le processus un instant.
    pub fn alive(&mut self) -> bool {
        matches!(self.child.try_wait(), Ok(None)) && ureq::get(&url(self.port, "/v2/capabilities")).timeout(Duration::from_secs(2)).call().is_ok()
    }

    /// Enregistre (une fois par signature) l'audio de reference d'une voix et renvoie son identifiant.
    pub fn speaker(&mut self, signature: &str, name: &str, wav_bytes: &[u8]) -> R<String> {
        if let Some(id) = self.ids.get(signature) {
            return Ok(id.clone());
        }
        let raw = post(self.port, "/v2/speakers", &json!({"label": name, "speaker_audio_base64": b64(wav_bytes), "speaker_audio_name": format!("{name}.wav")}), 300)?;
        let j: Value = serde_json::from_slice(&raw).map_err(e)?;
        let id = j["id"].as_str().or_else(|| j["speaker"]["id"].as_str()).ok_or("réponse Zonos sans identifiant de voix")?.to_string();
        self.ids.insert(signature.into(), id.clone());
        Ok(id)
    }

    fn once(&self, cfg: &Config, text: &str, lang: &str, speaker: &str, seed: i64) -> R<Vec<f32>> {
        let mut body = json!({"text": text, "language": language(lang), "stream": false, "format": "wav", "seed": seed,
            "speaker_embedding_id": speaker, "speaker_mode": if cfg.reference { "reference" } else { "embedding" }, "decoder": "full_mr"});
        if cfg.expressive {
            body["controls"] = json!({"disfluency.disfluent": 2, "delivery.conversational": 2});
        }
        let raw = post(self.port, "/v2/generate", &body, 900)?;
        let r = hound::WavReader::new(std::io::Cursor::new(raw)).map_err(e)?;
        let spec = r.spec();
        let samples: Vec<f32> = match spec.sample_format {
            hound::SampleFormat::Float => r.into_samples::<f32>().collect::<Result<_, _>>().map_err(e)?,
            hound::SampleFormat::Int => {
                let scale = (1i64 << (spec.bits_per_sample - 1)) as f32;
                r.into_samples::<i32>().map(|s| s.map(|v| v as f32 / scale)).collect::<Result<_, _>>().map_err(e)?
            }
        };
        let mono: Vec<f32> = samples.chunks(spec.channels as usize).map(|c| c.iter().sum::<f32>() / c.len() as f32).collect();
        Ok(resample(&mono, spec.sample_rate, crate::audio::SR))
    }

    /// Genere chaque `(texte envoye, langue, voix, texte attendu par Whisper)`, jusqu'a `cfg.passes` candidats chacun ;
    /// voir `best_of`. Le texte attendu est celui d'origine (avant dictionnaire de prononciation) : Whisper ecrit « RTX »,
    /// pas « R T X ».
    pub fn synth_many(&self, cfg: &Config, jobs: &[(&str, &str, &str, &str)], seed: i64, check: Check, cancel: &std::sync::atomic::AtomicBool) -> R<Vec<(Vec<f32>, f64)>> {
        let texts: Vec<(&str, &str)> = jobs.iter().map(|j| (j.3, j.1)).collect();
        best_of(&texts, cfg.passes, seed, &|j, s| self.once(cfg, jobs[j].0, jobs[j].1, jobs[j].2, s), check, cancel)
    }
}

/// Ce que Whisper entend (audio, langue), deja normalise comme le texte envoye ; `None` : rien compris ou Whisper en panne.
pub type Check<'a> = &'a (dyn Fn(&[f32], &str) -> Option<String> + Sync);

/// Une « tournee » genere un candidat pour chaque texte encore imparfait, et Whisper relit chacun pendant que le suivant
/// se genere (carte graphique et processeur travaillent ensemble). On s'arrete des qu'un texte a zero erreur ; sinon on
/// garde le candidat qui en a le moins. Un candidat muet, trop court ou que Whisper ne comprend pas vaut 1,0 (jamais
/// « parfait »). Retourne l'audio 24 kHz et le taux d'erreur de mots (0 partout si `passes` vaut 1 : pas de verification).
fn best_of(jobs: &[(&str, &str)], passes: u32, seed: i64, gen: &dyn Fn(usize, i64) -> R<Vec<f32>>, check: Check, cancel: &std::sync::atomic::AtomicBool) -> R<Vec<(Vec<f32>, f64)>> {
    let mut best: Vec<Option<(f64, Vec<f32>)>> = jobs.iter().map(|_| None).collect();
    // Meme a une seule passe, un candidat muet, trop court ou non fini (NaN) recoit un tour de relance.
    for round in 0..if passes <= 1 { 2 } else { passes } {
        let pending: Vec<usize> = (0..jobs.len()).filter(|&j| best[j].as_ref().map_or(true, |b| b.0 > 0.0)).collect();
        if pending.is_empty() {
            break;
        }
        let (tx, rx) = std::sync::mpsc::channel::<(usize, Vec<f32>)>();
        let (done_tx, done_rx) = std::sync::mpsc::channel::<(usize, Vec<f32>, f64)>();
        let produced: R<()> = std::thread::scope(move |s| {
            s.spawn(move || {
                for (j, pcm) in rx {
                    let score = if words(jobs[j].0).is_empty() {
                        0.0
                    } else if pcm.len() <= crate::audio::SR as usize / 4 || pcm.iter().any(|x| !x.is_finite()) {
                        1.0
                    } else if passes <= 1 {
                        0.0
                    } else {
                        check(&pcm, jobs[j].1).map_or(1.0, |h| wer(jobs[j].0, &h))
                    };
                    if done_tx.send((j, pcm, score)).is_err() {
                        break;
                    }
                }
            });
            for &j in &pending {
                if cancel.load(std::sync::atomic::Ordering::Relaxed) {
                    return Err(crate::cancelled());
                }
                // Une erreur au premier tour : une seule nouvelle tentative (autre graine) avant d'abandonner.
                // Aux tours suivants le morceau a deja un candidat : on le garde et on arrete la recherche.
                let pcm = match gen(j, seed + round as i64) {
                    Ok(p) => p,
                    Err(_) if round > 0 => break,
                    Err(_) => gen(j, seed + 1000)?,
                };
                if tx.send((j, pcm)).is_err() {
                    break;
                }
            }
            Ok(())
        });
        for (j, pcm, score) in done_rx {
            if best[j].as_ref().map_or(true, |b| score < b.0) {
                best[j] = Some((score, pcm));
            }
        }
        produced?;
    }
    best.into_iter()
        .map(|b| {
            b.map(|(s, mut p)| {
                // Un NaN restant (aucun candidat sain) rendrait muet tout le reste du rendu dans le filtre.
                p.iter_mut().filter(|x| !x.is_finite()).for_each(|x| *x = 0.0);
                (p, s)
            })
            .ok_or_else(|| "Zonos n'a produit aucun audio".to_string())
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_matches_reference() {
        assert_eq!(b64(b""), "");
        assert_eq!(b64(b"f"), "Zg==");
        assert_eq!(b64(b"fo"), "Zm8=");
        assert_eq!(b64(b"foobar"), "Zm9vYmFy");
    }

    #[test]
    fn wer_counts_word_edits() {
        assert_eq!(wer("Bonjour à tous.", "bonjour a tous"), 1.0 / 3.0);
        assert_eq!(wer("un deux trois", "un deux trois"), 0.0);
        assert_eq!(wer("", "x"), 0.0);
    }

    #[test]
    fn best_of_stops_at_zero_errors_and_keeps_the_best() {
        // Graine 0 : mauvais ; graine 1 : parfait ; le troisieme candidat ne doit pas etre genere.
        let calls = std::sync::atomic::AtomicUsize::new(0);
        let gen = |_: usize, seed: i64| -> R<Vec<f32>> {
            calls.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            Ok(vec![seed as f32; 7000])
        };
        let check = |pcm: &[f32], _: &str| Some(if pcm[0] == 1.0 { "bonjour a tous" } else { "bonjour" }.to_string());
        let r = best_of(&[("bonjour a tous", "fr")], 3, 0, &gen, &check, &std::sync::atomic::AtomicBool::new(false)).unwrap();
        assert_eq!((r[0].0[0], r[0].1, calls.load(std::sync::atomic::Ordering::Relaxed)), (1.0, 0.0, 2));
        // Une seule passe : pas de verification (score 0), un seul appel.
        let r = best_of(&[("a", "fr"), ("b", "fr")], 1, 5, &gen, &check, &std::sync::atomic::AtomicBool::new(false)).unwrap();
        assert_eq!((r.len(), r[1].1), (2, 0.0));
    }

    #[test]
    fn best_of_retries_nan_and_short_candidates_even_with_one_pass() {
        let gen = |_: usize, seed: i64| -> R<Vec<f32>> {
            Ok(match seed {
                0 => vec![f32::NAN; 7000],
                _ => vec![0.1; 7000],
            })
        };
        let none = |_: &[f32], _: &str| None;
        let r = best_of(&[("bonjour", "fr")], 1, 0, &gen, &none, &std::sync::atomic::AtomicBool::new(false)).unwrap();
        assert!(r[0].0.iter().all(|x| x.is_finite()) && r[0].1 == 0.0);
        // Aucun candidat sain : le NaN est remplace par du silence et le score reste a 1.
        let all_nan = |_: usize, _: i64| -> R<Vec<f32>> { Ok(vec![f32::NAN; 7000]) };
        let r = best_of(&[("bonjour", "fr")], 1, 0, &all_nan, &none, &std::sync::atomic::AtomicBool::new(false)).unwrap();
        assert!(r[0].0.iter().all(|x| *x == 0.0) && r[0].1 == 1.0);
    }

    #[test]
    fn best_of_keeps_the_best_when_a_later_round_fails() {
        let gen = |_: usize, seed: i64| -> R<Vec<f32>> { if seed == 0 { Ok(vec![0.2; 7000]) } else { Err("HTTP 500".into()) } };
        let bad = |_: &[f32], _: &str| Some("autre chose".to_string());
        let r = best_of(&[("bonjour a tous", "fr")], 3, 0, &gen, &bad, &std::sync::atomic::AtomicBool::new(false)).unwrap();
        assert_eq!(r[0].0.len(), 7000, "le premier candidat est garde malgre l'erreur du tour suivant");
        // Erreur des le premier tour : une nouvelle tentative, puis echec.
        let always = |_: usize, _: i64| -> R<Vec<f32>> { Err("HTTP 500".into()) };
        assert!(best_of(&[("bonjour", "fr")], 3, 0, &always, &bad, &std::sync::atomic::AtomicBool::new(false)).is_err());
    }

    #[test]
    fn best_of_never_accepts_silent_or_unchecked_candidates() {
        // Graine 0 : 100 echantillons (muet) ; graine 1 : audio correct. Le muet ne doit pas etre garde.
        let gen = |_: usize, seed: i64| -> R<Vec<f32>> { Ok(vec![0.5; if seed == 0 { 100 } else { 7000 }]) };
        let heard = |_: &[f32], _: &str| Some("bonjour a tous".to_string());
        let r = best_of(&[("bonjour a tous", "fr")], 3, 0, &gen, &heard, &std::sync::atomic::AtomicBool::new(false)).unwrap();
        assert_eq!((r[0].0.len(), r[0].1), (7000, 0.0));
        // Whisper ne comprend rien (ou est en panne) : jamais « parfait », toutes les passes sont utilisees.
        let calls = std::sync::atomic::AtomicUsize::new(0);
        let gen = |_: usize, _: i64| -> R<Vec<f32>> {
            calls.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            Ok(vec![0.5; 7000])
        };
        let nothing = |_: &[f32], _: &str| None;
        let r = best_of(&[("bonjour a tous", "fr")], 3, 0, &gen, &nothing, &std::sync::atomic::AtomicBool::new(false)).unwrap();
        assert_eq!((r[0].1, calls.load(std::sync::atomic::Ordering::Relaxed)), (1.0, 3));
    }

    #[test]
    fn whisper_digits_match_spoken_numbers() {
        // Le texte envoye a Zonos a les nombres en lettres ; Whisper ecrit « 22 » : une fois normalise, plus d'erreur.
        let heard = crate::normalize::numbers_to_words("Il y a 22 chats", "fr");
        assert_eq!(wer("il y a vingt-deux chats", &heard), 0.0, "{heard}");
    }

    #[test]
    fn resample_keeps_duration() {
        let x = vec![0.5f32; 44100];
        let y = resample(&x, 44100, 24000);
        assert!((y.len() as i64 - 24000).abs() <= 1);
        assert!((y[12000] - 0.5).abs() < 0.02);
    }
}
