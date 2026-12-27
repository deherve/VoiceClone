//! Moteur Pocket TTS (Kyutai, ~100 M de parametres, voix clonee a partir d'un court extrait) : un `pocket-tts-server` local,
//! lance a la demande sur un port libre (127.0.0.1). Chaque langue a son propre modele : un serveur par langue, demarre quand
//! un morceau dans cette langue est a dire. Tourne sur le processeur (plus rapide que Vulkan pour un si petit modele).
use crate::{e, zonos::{b64, free_port}, R};
use serde_json::{json, Value};
use std::{
    collections::HashSet,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    time::{Duration, Instant},
};

/// (code de langue, paquet de langue Pocket TTS). Un paquet = un modele + ses voix, a ne pas melanger.
pub const PACKS: &[(&str, &str)] = &[("fr", "french"), ("en", "english_2026-09")];

pub fn pack(code: &str) -> Option<&'static str> {
    PACKS.iter().find(|p| p.0 == code).map(|p| p.1)
}

pub fn supports(code: &str) -> bool {
    pack(code).is_some()
}

/// Fichiers d'un paquet dans le dossier des modeles : (modele, voix predefinies).
pub fn files(pack: &str) -> (String, String) {
    (format!("pocket/pocket-tts-{pack}-Q8_0.gguf"), format!("pocket/pocket-tts-{pack}-voices.gguf"))
}

/// Dossier du moteur : variable VOICECLONE_POCKET, sinon `pocket` a cote du programme.
pub fn home() -> Option<PathBuf> {
    let d = std::env::var("VOICECLONE_POCKET").map(PathBuf::from).ok().or_else(|| std::env::current_exe().ok()?.parent().map(|p| p.join("pocket")))?;
    d.join("pocket-tts-server.exe").is_file().then_some(d)
}

pub struct Server {
    child: Child,
    port: u16,
    voices: HashSet<String>, // voix deja enregistrees sur ce serveur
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
    let r = ureq::AgentBuilder::new().timeout(Duration::from_secs(secs)).build().post(&url(port, path)).set("Content-Type", "application/json").send_string(&body.to_string());
    match r {
        Ok(resp) => {
            let mut v = vec![];
            std::io::Read::read_to_end(&mut resp.into_reader(), &mut v).map_err(e)?;
            Ok(v)
        }
        Err(ureq::Error::Status(code, resp)) => Err(format!("Pocket TTS HTTP {code}: {}", resp.into_string().unwrap_or_default().chars().take(300).collect::<String>())),
        Err(x) => Err(format!("Pocket TTS : {x}")),
    }
}

impl Server {
    /// Lance le serveur d'un paquet de langue et attend qu'il reponde.
    pub fn start(home: &Path, models: &Path, pack: &str, log: &Path) -> R<Server> {
        let (model, voices) = files(pack);
        let (model, voices) = (models.join(model), models.join(voices));
        for f in [&model, &voices] {
            if !f.is_file() {
                return Err(tr!("modèle Pocket TTS introuvable : {}", "Pocket TTS model not found: {}", f.display()));
            }
        }
        let logf = std::fs::File::create(log).map_err(e)?;
        let port = free_port()?;
        let exe = home.join("pocket-tts-server.exe");
        let mut cmd = Command::new(&exe);
        cmd.arg("--model").arg(&model).arg("--voices").arg(&voices).args(["--device", "CPU", "--host", "127.0.0.1", "--port", &port.to_string()])
            .stdout(Stdio::from(logf.try_clone().map_err(e)?)).stderr(Stdio::from(logf)).stdin(Stdio::null());
        crate::components::tune_child(&mut cmd, &exe);
        #[cfg(windows)]
        std::os::windows::process::CommandExt::creation_flags(&mut cmd, 0x0800_0000);
        let child = cmd.spawn().map_err(|x| tr!("impossible de lancer pocket-tts-server : {}", "cannot start pocket-tts-server: {}", x))?;
        crate::jobs::adopt(&child);
        let mut s = Server { child, port, voices: HashSet::new() };
        let t0 = Instant::now();
        loop {
            if let Some(st) = s.child.try_wait().map_err(e)? {
                return Err(tr!("pocket-tts-server s'est arrêté ({}) : voir {}", "pocket-tts-server stopped ({}): see {}", st, log.display()));
            }
            if ureq::get(&url(port, "/v1/models")).timeout(Duration::from_secs(2)).call().is_ok() {
                return Ok(s);
            }
            if t0.elapsed() > Duration::from_secs(60) {
                return Err(tr!("pocket-tts-server ne répond pas (60 s)", "pocket-tts-server does not answer (60 s)"));
            }
            std::thread::sleep(Duration::from_millis(200));
        }
    }

    /// Le processus tourne et repond (apres un arret brutal, `try_wait` peut encore voir le processus un instant).
    pub fn alive(&mut self) -> bool {
        matches!(self.child.try_wait(), Ok(None)) && ureq::get(&url(self.port, "/v1/models")).timeout(Duration::from_secs(2)).call().is_ok()
    }

    /// Enregistre (une fois) l'audio de reference d'une voix sous `name` : le serveur l'encode (30 s au plus).
    pub fn register(&mut self, name: &str, wav: &[u8]) -> R<()> {
        if self.voices.contains(name) {
            return Ok(());
        }
        post(self.port, "/v1/audio/voices", &json!({"name": name, "wav_b64": b64(wav)}), 120)?;
        self.voices.insert(name.into());
        Ok(())
    }

    /// Dit `text` avec la voix `name` : audio 24 kHz mono.
    pub fn speak(&mut self, name: &str, text: &str, seed: i64) -> R<Vec<f32>> {
        let wav = post(self.port, "/v1/audio/speech", &json!({"model": "pocket-tts", "input": text, "voice": name, "response_format": "wav", "seed": seed}), 300)?;
        decode_wav(&wav)
    }
}

/// WAV (16 bits ou flottant, mono, 24 kHz) -> echantillons.
pub(crate) fn decode_wav(bytes: &[u8]) -> R<Vec<f32>> {
    let mut r = hound::WavReader::new(std::io::Cursor::new(bytes)).map_err(|x| tr!("audio Pocket TTS illisible : {}", "unreadable Pocket TTS audio: {}", x))?;
    let spec = r.spec();
    if spec.channels != 1 || spec.sample_rate != crate::audio::SR {
        return Err(tr!("audio Pocket TTS inattendu ({} voie(s), {} Hz)", "unexpected Pocket TTS audio ({} channel(s), {} Hz)", spec.channels, spec.sample_rate));
    }
    match spec.sample_format {
        hound::SampleFormat::Int => r.samples::<i16>().map(|s| s.map(|v| v as f32 / 32768.0).map_err(e)).collect(),
        hound::SampleFormat::Float => r.samples::<f32>().map(|s| s.map_err(e)).collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn languages_map_to_their_pack_and_files() {
        assert_eq!(pack("fr"), Some("french"));
        assert_eq!(pack("en"), Some("english_2026-09"));
        assert!(!supports("ja"));
        assert_eq!(files("french").0, "pocket/pocket-tts-french-Q8_0.gguf");
    }

    #[test]
    fn wav_decoding_checks_the_format() {
        let make = |rate: u32, ch: u16| {
            let mut c = std::io::Cursor::new(Vec::new());
            let spec = hound::WavSpec { channels: ch, sample_rate: rate, bits_per_sample: 16, sample_format: hound::SampleFormat::Int };
            let mut w = hound::WavWriter::new(&mut c, spec).unwrap();
            for _ in 0..4 {
                w.write_sample(16384i16).unwrap();
            }
            w.finalize().unwrap();
            c.into_inner()
        };
        assert_eq!(decode_wav(&make(24000, 1)).unwrap(), vec![0.5; 4]);
        assert!(decode_wav(&make(16000, 1)).is_err());
        assert!(decode_wav(&make(24000, 2)).is_err());
        assert!(decode_wav(b"pas un wav").is_err());
    }
}
