# Changelog

Versions go up by 0.0.1; after the digit 9 the next tens digit is used: 0.1.8 → 0.1.9 → 0.2.0 → … → 0.9.9 → 1.0.0.
Each release on GitHub carries the notes of its section below (English, then French).

Les versions avancent de 0.0.1 ; après le chiffre 9 on passe à la dizaine suivante : 0.1.8 → 0.1.9 → 0.2.0 → … → 0.9.9 → 1.0.0.
Chaque release GitHub reprend les notes de sa section ci-dessous (anglais, puis français).

## 0.2.9 - 2026-12-27

**English**
- **New engine: Pocket TTS** (Kyutai, CC-BY 4.0; GGUF port by Serveurperso). Settings > Models > Pocket TTS downloads a French and an English model (616 MB in all), then pick it in the list above the text. Small (about 100 M parameters), it runs on the processor (about 8 times faster than real time here, no video memory used) and clones a voice from a few seconds of audio. One local server per language, started on demand. Measured on this PC: 2 to 4 % word errors in French and English.
- The server (`pocket` folder, about 3 MB) is built by `build-pocket.cmd` (pinned commit) and shipped in the archive with its licences.
- A language Pocket TTS does not have (anything but French and English for now) is read with English, with a warning.
- Considered and not added: OmniVoice (good quality, but its weights are CC-BY-NC, non-commercial), Chatterbox multilingual (GGUF only through an unmerged llama.cpp branch), MOSS-TTS (5 to 17 GB, restricted access), Fish S2 Pro (research licence).

**Français**
- **Nouveau moteur : Pocket TTS** (Kyutai, CC-BY 4.0 ; portage GGUF de Serveurperso). Paramètres > Modèles > Pocket TTS télécharge un modèle français et un modèle anglais (616 Mo en tout), puis on le choisit dans la liste au-dessus du texte. Petit (environ 100 M de paramètres), il tourne sur le processeur (environ 8 fois plus vite que le temps réel ici, aucune mémoire vidéo) et clone une voix à partir de quelques secondes d'audio. Un serveur local par langue, lancé à la demande. Mesuré sur ce PC : 2 à 4 % d'erreurs de mots en français et en anglais.
- Le serveur (dossier `pocket`, environ 3 Mo) est compilé par `build-pocket.cmd` (commit figé) et livré dans l'archive avec ses licences.
- Une langue absente de Pocket TTS (tout sauf le français et l'anglais pour l'instant) est lue avec l'anglais, avec un avertissement.
- Étudiés et non ajoutés : OmniVoice (bonne qualité, mais poids CC-BY-NC, non commercial), Chatterbox multilingue (GGUF seulement via une branche llama.cpp non fusionnée), MOSS-TTS (5 à 17 Go, accès restreint), Fish S2 Pro (licence de recherche).

## 0.2.8 - 2026-12-27

**English**
- **Zonos works on a clean PC**: the Zonos server needs `ffmpeg.exe` to read a voice's reference audio, and it was not in the archive (Zonos failed with "could not decode the reference audio"). Settings > Models > Components and tools now has an **ffmpeg** entry: one click downloads it from gyan.dev (119 MB, SHA-256 fixed in the program, only `ffmpeg.exe` is kept) into the VoiceClone data folder. An ffmpeg already in your PATH is also used.
- If ffmpeg is missing, Zonos now says so and points to Settings, instead of a raw HTTP 400 error.
- Tested on a clean Windows 11 virtual machine: install, model downloads, Qwen3-TTS and Zonos generation (with Whisper word check), Cancel button.

**Français**
- **Zonos fonctionne sur un PC vierge** : le serveur Zonos a besoin de `ffmpeg.exe` pour lire l'audio de référence d'une voix, et il n'était pas dans l'archive (Zonos échouait avec « could not decode the reference audio »). Paramètres > Modèles > Composants et outils propose maintenant **ffmpeg** : un clic le télécharge depuis gyan.dev (119 Mo, SHA-256 fixé dans le programme, seul `ffmpeg.exe` est conservé) dans le dossier de données de VoiceClone. Un ffmpeg déjà présent dans le PATH est aussi utilisé.
- Si ffmpeg manque, Zonos le dit et renvoie vers les Paramètres, au lieu d'une erreur HTTP 400 brute.
- Testé sur une machine virtuelle Windows 11 vierge : installation, téléchargement des modèles, génération Qwen3-TTS et Zonos (avec vérification des mots par Whisper), bouton Annuler.

## 0.2.7 - 2026-12-27

**English**
- **The program starts on any Windows 10/11 PC**: the official Vulkan loader (`vulkan-1.dll`, LunarG, signed) is now in the archive, next to VoiceClone.exe and in `zonos`. Before, a PC without a recent graphics driver refused to open the program at all (error 0xC0000135) instead of falling back to the processor. Whisper and the writing assistant now find the Visual C++ runtimes shipped with the program and no longer load DLLs from the current folder.
- **Generation can be cancelled** (Cancel button, with an elapsed-time counter). The computer no longer goes to sleep during a long render.
- **Safer Zonos rendering**: a silent, too short or non-finite (NaN) candidate is retried even with a single pass; an error in a retry round keeps the best candidate already obtained instead of losing the whole render; the word check compares with the original text (so the pronunciation dictionary no longer costs extra passes); a Zonos server that answers HTTP 5xx is restarted; languages Zonos cannot read now trigger a warning; missing reference-cloning models fall back to the voice fingerprint with a warning.
- **A NaN in one piece no longer silences the rest of the audio** (the filter now sanitises the whole signal).
- **Text normalisation**: "50 %" and "20 €" with a non-breaking space are read correctly; English decimals are read digit by digit ("3.14" → "three point one four").
- **Data safety**: a generation whose voice was deleted during a long render is still saved; voice names are validated like voice tags; sample files can no longer collide; `export-voice <name> <folder>` writes one sub-folder per voice (two voices no longer overwrite each other) and never deletes unrelated files; `import-voices` accepts the folder of a single voice; reserved Windows names (`Nul.wav`) are avoided.
- **Writing assistant**: "Replace" can no longer erase your text with an empty result; Enter in a field no longer closes the window and cancels the generation; underscores in voice names are kept; unfinished model "thinking" is never read aloud.
- **Microphone**: the browser's echo cancellation, noise suppression and auto gain are off (they altered the voice to clone); a double click no longer opens two recordings; the guided text is saved as the transcript only if you read long enough; imports over 100 MB are refused.
- **First launch**: a banner leads to the model download when none is installed. The model preloads again after any engine, GPU or model change. Only one VoiceClone window can run at a time; a failure to open the data folder now shows a message instead of exiting silently.
- **Downloads**: file size must be announced by the server, extra bytes are refused, a resumed download must continue at the right offset, free disk space is checked first, and an update archive must carry the version of the release. The window no longer freezes during heavy commands (audio read, enhancement, voice quality, import/export, GPU change, Whisper removal).
- **MCP connector**: `output_path` refuses network paths, JSON-RPC batches get a clear error, `seed` must be an integer, `list_generations` is capped at 200. `powershell` and `explorer` are launched from the Windows folder.
- **Tests**: the HTTP guards (Origin, Host, 404/405/400) are now tested, and tests no longer depend on the `VOICECLONE_MODELS` variable.

**Français**
- **Le programme démarre sur tout PC Windows 10/11** : le loader Vulkan officiel (`vulkan-1.dll`, LunarG, signé) est maintenant dans l'archive, à côté de VoiceClone.exe et dans `zonos`. Avant, un PC sans pilote graphique récent refusait d'ouvrir le programme (erreur 0xC0000135) au lieu de se rabattre sur le processeur. Whisper et l'assistant d'écriture trouvent maintenant les runtimes Visual C++ livrés avec le programme et ne chargent plus de DLL du dossier courant.
- **La génération peut être annulée** (bouton Annuler, avec compteur de temps). L'ordinateur ne se met plus en veille pendant un long rendu.
- **Rendu Zonos plus sûr** : un candidat muet, trop court ou non fini (NaN) est refait même avec une seule passe ; une erreur dans un tour de rattrapage garde le meilleur candidat déjà obtenu au lieu de perdre tout le rendu ; la vérification des mots compare au texte d'origine (le dictionnaire de prononciation ne coûte plus de passes en trop) ; un serveur Zonos qui répond HTTP 5xx est relancé ; une langue que Zonos ne sait pas lire déclenche un avertissement ; sans les modèles du clonage de référence, repli sur l'empreinte de voix avec avertissement.
- **Un NaN dans un morceau ne rend plus muet le reste de l'audio** (le filtre nettoie tout le signal).
- **Normalisation du texte** : « 50 % » et « 20 € » avec espace insécable sont lus correctement ; les décimales anglaises sont lues chiffre par chiffre (« 3.14 » → « three point one four »).
- **Sécurité des données** : une génération dont la voix a été supprimée pendant un long rendu est quand même enregistrée ; les noms de voix sont validés comme les balises de voix ; les fichiers d'échantillons ne peuvent plus se télescoper ; `export-voice <nom> <dossier>` écrit un sous-dossier par voix (deux voix ne s'écrasent plus) et ne supprime jamais d'autres fichiers ; `import-voices` accepte le dossier d'une seule voix ; les noms réservés de Windows (`Nul.wav`) sont évités.
- **Assistant d'écriture** : « Remplacer » ne peut plus effacer votre texte avec un résultat vide ; Entrée dans un champ ne ferme plus la fenêtre ni n'annule la génération ; les tirets bas des noms de voix sont conservés ; une « réflexion » inachevée du modèle n'est jamais lue à voix haute.
- **Micro** : l'annulation d'écho, la suppression de bruit et le gain automatique du navigateur sont coupés (ils altéraient la voix à cloner) ; un double clic n'ouvre plus deux enregistrements ; le texte guidé n'est gardé comme transcription que si vous avez lu assez longtemps ; les imports de plus de 100 Mo sont refusés.
- **Premier lancement** : un bandeau mène au téléchargement des modèles quand aucun n'est installé. Le modèle se préchauffe de nouveau après tout changement de moteur, de GPU ou de modèle. Une seule fenêtre VoiceClone à la fois ; si le dossier de données ne s'ouvre pas, un message s'affiche au lieu d'une sortie silencieuse.
- **Téléchargements** : le serveur doit annoncer la taille, les octets en trop sont refusés, une reprise doit repartir au bon endroit, l'espace disque libre est vérifié avant, et l'archive de mise à jour doit porter la version de la release. La fenêtre ne gèle plus pendant les commandes lourdes (lecture audio, amélioration, qualité de voix, import/export, changement de GPU, suppression de Whisper).
- **Connecteur MCP** : `output_path` refuse les chemins réseau, les lots JSON-RPC reçoivent une erreur claire, `seed` doit être un entier, `list_generations` est plafonné à 200. `powershell` et `explorer` sont lancés depuis le dossier Windows.
- **Tests** : les garde-fous HTTP (Origin, Host, 404/405/400) sont maintenant testés, et les tests ne dépendent plus de la variable `VOICECLONE_MODELS`.

## 0.2.6 - 2026-12-27

**English**
- **Zonos word check no longer accepts bad pieces**: a silent, too short or unintelligible candidate (or a Whisper failure) used to be kept as "perfect"; it now counts as an error and is regenerated, and a warning lists pieces that still have word errors after all passes. Whisper's output is normalised like the text sent (digits vs spelled-out numbers), so a correct piece such as "Il y a 22 chats" now passes on the first try instead of using all 4 passes. Without Whisper installed, Zonos uses a single pass.
- **Zonos server restarts by itself**: a stopped or crashed `zonos3-server` is detected and relaunched instead of making every later generation fail. Zonos and Whisper servers now listen on a free port chosen at each launch, so no other program can impersonate them on a known port.
- **No more frozen window**: unloading the model, changing engine or deleting a Zonos model while a Zonos generation runs now answers "generation in progress" instead of freezing until it ends (settings stay unchanged).
- **A stuck Whisper server is discarded** (it used to be reused, waiting up to 5 minutes each time); the delay is now 2 minutes.
- **Models folder that is a dead link**: the program opens instead of crashing, and the download names the folder ("the folder … is a link whose target no longer exists").

**Français**
- **La vérification des mots Zonos n'accepte plus les morceaux défectueux** : un candidat muet, trop court ou incompréhensible (ou une panne de Whisper) était gardé comme « parfait » ; il compte maintenant comme une erreur et est regénéré, et un avertissement signale les morceaux qui gardent des erreurs de mots après toutes les passes. La sortie de Whisper est normalisée comme le texte envoyé (chiffres et nombres en lettres) : un morceau correct comme « Il y a 22 chats » passe maintenant dès la première tentative au lieu d'utiliser les 4 passes. Sans Whisper installé, Zonos fait une seule passe.
- **Le serveur Zonos se relance tout seul** : un `zonos3-server` arrêté ou planté est détecté et relancé, au lieu de faire échouer toutes les générations suivantes. Les serveurs Zonos et Whisper écoutent sur un port libre choisi à chaque lancement : aucun autre programme ne peut se faire passer pour eux sur un port connu.
- **Plus de fenêtre gelée** : décharger le modèle, changer de moteur ou supprimer un modèle Zonos pendant une génération Zonos répond maintenant « génération en cours » au lieu de geler jusqu'à la fin (les réglages restent inchangés).
- **Un serveur Whisper bloqué est écarté** (il était réutilisé, avec jusqu'à 5 minutes d'attente à chaque fois) ; le délai passe à 2 minutes.
- **Dossier des modèles qui est un lien cassé** : le programme s'ouvre au lieu de planter, et le téléchargement nomme le dossier (« le dossier … est un lien dont la cible n'existe plus »).

## 0.2.5 - 2026-12-18

**English**
- **Faster Zonos with word check**: Whisper re-reads a candidate while the next one is generated (GPU and processor work together), and Whisper now stays loaded in a resident server instead of being relaunched for every check (whisper-cli remains the fallback; about 0.3 GB of RAM until the program closes). Measured with 4 passes on an RX 6700 XT: 57 s of audio 47.1 s -> 40.2 s, a short sentence 3.3 s -> 2.7 s. Qwen3-TTS speed is unchanged (about 9 times faster than real time on long texts).
- **Model preloaded while you type**: the first keystroke in the editor loads the model (or starts the Zonos server) in the background, so the first generation no longer waits 4 to 12 s for it.

**Français**
- **Zonos plus rapide avec vérification des mots** : Whisper relit un candidat pendant que le suivant se génère (carte graphique et processeur travaillent ensemble), et Whisper reste chargé dans un serveur résident au lieu d'être relancé à chaque vérification (whisper-cli reste le secours ; environ 0,3 Go de RAM jusqu'à la fermeture du programme). Mesuré avec 4 passes sur une RX 6700 XT : 57 s d'audio 47,1 s -> 40,2 s, une phrase courte 3,3 s -> 2,7 s. La vitesse de Qwen3-TTS est inchangée (environ 9 fois plus rapide que le temps réel sur un long texte).
- **Modèle préchargé pendant la frappe** : la première frappe dans l'éditeur charge le modèle (ou lance le serveur Zonos) en arrière-plan ; la première génération n'attend plus 4 à 12 s.

## 0.2.4 - 2026-11-14

**English**
- **Second engine: Zonos 3-Mini** (Zyphra, local, Vulkan). Settings > Models > Zonos 3-Mini downloads its models (about 3.4 GB; reference cloning from an audio file adds 5.6 GB). The server ships in the archive (folder "zonos"). Each piece is generated up to 4 times with different seeds, Whisper re-reads every candidate and the one with the fewest word errors is kept (needs Whisper); expressive mode (hesitations, conversational tone) is optional.
- **Model list above the text editor**: every downloaded model (Qwen3-TTS variants and Zonos) can be chosen at generation time, without going through Settings. The library shows which model generated each sound.
- **Fix, endless generation**: the end of a Qwen generation could wait on a lock it already held. A piece that never ends (the small 0.6B models never stop speaking) is now capped by the text length and retried with other seeds.
- **Qwen3-TTS 0.6B models removed** (Q8 and Q4, under 1 GB): they caused transcription errors and runaway speech. Files already downloaded are left on disk; the app falls back to the 1.7B Q8.

**Français**
- **Second moteur : Zonos 3-Mini** (Zyphra, local, Vulkan). Paramètres > Modèles > Zonos 3-Mini télécharge ses modèles (environ 3,4 Go ; le clonage par audio de référence en ajoute 5,6). Le serveur est livré dans l'archive (dossier « zonos »). Chaque morceau est généré jusqu'à 4 fois avec des graines différentes, Whisper relit chaque candidat et celui qui a le moins d'erreurs de mots est gardé (Whisper requis) ; le mode expressif (hésitations, ton conversationnel) est facultatif.
- **Liste des modèles au-dessus de l'éditeur** : tous les modèles téléchargés (variantes Qwen3-TTS et Zonos) se choisissent au moment de générer, sans passer par les Paramètres. La bibliothèque indique le modèle qui a généré chaque son.
- **Correction, génération interminable** : la fin d'une génération Qwen pouvait attendre un verrou qu'elle tenait déjà. Un morceau qui ne s'arrête jamais (les petits modèles 0.6B ne cessent pas de parler) est maintenant plafonné d'après la longueur du texte et regénéré avec d'autres graines.
- **Modèles Qwen3-TTS 0.6B retirés** (Q8 et Q4, moins de 1 Go) : ils provoquaient des erreurs de transcription et des paroles sans fin. Les fichiers déjà téléchargés restent sur le disque ; l'application revient au 1.7B Q8.

## 0.2.3 - 2026-11-13

**English**
- **Faster synthesis**: the engine now computes up to 4 pieces of a text together (chosen from the free video memory: 4 with about 11 GB free, 1 on a small card, 2 when it cannot be measured). Measured on an RX 6700 XT: a 12-minute text goes from 154 s to 85 s (-45 %), a one-minute text from 12 s to 7 s, the first generation from 17 s to 12 s. The output is unchanged in quality (same transcription accuracy) and still reproducible (identical files for identical requests). Video memory peak: 5.2 GB -> 7.9 GB.
- **Faster MP3 export**: the encoder uses LAME's recommended "near best" setting, 2.8 times faster on real speech, same file size.
- **Stability**: an empty audio buffer from the engine could crash the program; a text with nothing to say (punctuation only, a word replaced by nothing) is now ignored or reported as empty; the engine no longer stays blocked after a panic; a failing piece stops the others at once; Chinese and Japanese texts are split into sentences; the main voice is no longer required when the text only uses voice tags; the history never keeps a half-written generation; one memory reservation for the whole audio (lower peak on hour-long texts).
- **Processes and installs**: llama-server and whisper-cli now die with the application (no 2.4 GB server left behind when closing during a writing); downloads have network timeouts; Whisper and llama.cpp are unpacked in a temporary folder then renamed (no half-installed engine); concurrent transcriptions no longer overwrite each other's temporary file; the update script never copies while the application is still running and only stops servers of its own folder; unpacking checks the real size written.
- **Voices and exports**: an unreadable bundled voice no longer prevents the next ones (Zen included) from being imported; two voices with similar names no longer overwrite each other's export or track files; inconsistent data and NaN samples no longer make the quality assistant or the exports panic.
- **Interface** (12 fixes): a new generation could show the waveform of an older deleted one; the connection instructions showed an empty folder; "Clear" in phonetic mode lost the next text; keyboard focus was lost in the Settings tabs and when leaving a transcript; the writing window announced "0 MB" before Settings had been opened; fast clicks on two "Play" buttons left the buttons out of sync; Ctrl+Enter could start a generation for a voice without samples; an unknown quality code could break the voice list; confirmation boxes now focus "Cancel"; a failing recorder released neither the microphone nor its timer; a border colour fixed for one theme.
- Cleaning: no dead code left (one unused constant removed, redundant style rules removed), PowerShell calls without a flashing console window, help of the command line completed, 74 automated tests.

**Français**
- **Synthèse plus rapide** : le moteur calcule maintenant jusqu'à 4 morceaux d'un texte ensemble (le nombre dépend de la mémoire vidéo libre : 4 avec environ 11 Go libres, 1 sur une petite carte, 2 quand elle ne se mesure pas). Mesuré sur une RX 6700 XT : un texte de 12 minutes passe de 154 s à 85 s (-45 %), un texte d'une minute de 12 s à 7 s, la première génération de 17 s à 12 s. La qualité est inchangée (même exactitude de transcription) et le résultat reste reproductible (fichiers identiques pour des demandes identiques). Pic de mémoire vidéo : 5,2 Go -> 7,9 Go.
- **Export MP3 plus rapide** : l'encodeur utilise le réglage « near best » recommandé par LAME, 2,8 fois plus rapide sur de la vraie parole, pour une taille de fichier identique.
- **Stabilité** : un tampon audio vide renvoyé par le moteur pouvait faire planter le programme ; un texte sans rien à dire (ponctuation seule, mot remplacé par du vide) est maintenant ignoré ou signalé vide ; le moteur ne reste plus bloqué après une panique ; un morceau qui échoue arrête aussitôt les autres ; les textes chinois et japonais sont découpés en phrases ; la voix principale n'est plus exigée quand le texte n'utilise que des balises de voix ; l'historique ne garde jamais une génération à moitié écrite ; une seule réservation de mémoire pour tout l'audio (pic plus bas sur les textes d'une heure).
- **Processus et installations** : llama-server et whisper-cli meurent maintenant avec l'application (plus de serveur de 2,4 Go oublié si on ferme pendant une écriture) ; les téléchargements ont des délais réseau ; Whisper et llama.cpp sont décompressés dans un dossier temporaire puis renommés (plus de moteur à moitié installé) ; deux transcriptions simultanées ne s'écrasent plus leur fichier temporaire ; le script de mise à jour ne copie jamais tant que l'application tourne et n'arrête que les serveurs de son propre dossier ; la décompression vérifie la taille réellement écrite.
- **Voix et exports** : une voix livrée illisible n'empêche plus l'import des suivantes (Zen comprise) ; deux voix aux noms proches ne s'écrasent plus leur export ni leurs pistes ; des données incohérentes ou des échantillons NaN ne font plus paniquer l'assistant de qualité ni les exports.
- **Interface** (12 corrections) : une nouvelle génération pouvait afficher la forme d'onde d'une ancienne supprimée ; les instructions de connexion affichaient un dossier vide ; « Effacer » en mode phonétique faisait perdre le texte suivant ; le focus clavier se perdait dans les onglets des Paramètres et en quittant une transcription ; la fenêtre d'écriture annonçait « 0 Mo » avant d'avoir ouvert les Paramètres ; deux clics rapides sur « Écouter » désynchronisaient les boutons ; Ctrl+Entrée pouvait lancer une génération pour une voix sans échantillon ; un code de qualité inconnu pouvait casser la liste des voix ; les confirmations placent le focus sur « Annuler » ; un enregistreur en échec ne rendait ni le micro ni son minuteur ; une couleur de bordure fixée pour un seul thème.
- Nettoyage : plus de code mort (une constante inutilisée et des règles de style redondantes retirées), appels PowerShell sans console qui clignote, aide de la ligne de commande complétée, 74 tests automatiques.

## 0.2.2 - 2026-11-13

**English**
- **Write with AI (local)**: an icon above the text box opens a window to describe a story or a dialogue; a light AI (Qwen3 4B Instruct, Apache 2.0, French and English, run by llama.cpp with Vulkan) writes it with your `[Voice]` tags and `[pause]` tags. Choose the type (dialogue or story), the language, the tone (natural, warm, cheerful, dramatic, funny, calm), the voices and the **reading time in minutes (15 seconds to 2 hours)**. The number of words comes from the measured speech rate of the synthetic voice (about 185 words per minute for a lively dialogue, 158 for a calm story); texts of more than about 280 words are planned first, then written in parts, each part getting the plan and the end of the previous one, so a one-hour podcast stays coherent. The text already written stays visible if you cancel. Measured: 60 minutes asked, 62.5 minutes read (11,350 words, 40 parts, written in under 5 minutes). Installed from Settings > Models (engine 37 MB and model 2.4 GB, SHA-256 checked); the server only runs during a request, on 127.0.0.1. Command line: `voiceclone-server write`.
- **Pauses and intonation in written texts**: the AI adds `[pause 0.5s]`, `[pause 1s]` and `[pause 2s]`, and writes with the punctuation and interjections that drive the voice's intonation (measured: lively text gives 8 to 13 semitones of pitch range, flat text about 5). Dialogues are checked so that every line has a speaker tag (one retry if not).
- **Phonetic version**: an "Original | Phonetic" switch at the top right of the text box rewrites a French text the way a French speaker says it: about sixty English or technical words respelled ("cloud" -> "claoude"), acronyms spelled out ("GPU" -> "gé pé u"), numbers in words. Tags are untouched, your dictionary comes first, each version stays editable.
- **Pronunciation dictionary and numbers in words** (new Settings tab): replacements applied before synthesis, and numbers (French and English: integers, decimals, %, euros, dollars) written out in words. The displayed text, the history and the subtitles keep the original spelling.
- **Automatic transcription (Whisper, local)**: "Transcribe" button on each sample; whisper.cpp and the small model (190 MB) are installed from Settings > Models, SHA-256 checked. Command line: `voiceclone-server transcribe`.
- **Subtitles and per-voice tracks**: every new generation keeps its timeline; "SRT" saves subtitles (one per sentence) and "Tracks" (multi-voice texts) writes one WAV per voice of the same length plus the subtitles.
- **Estimates under the text box**: characters, words, dialogue duration and generation time, calibrated on your last generation; the voice is no longer shown when the text contains voice tags.
- Behind the scenes: new modules for transcription, writing, pronunciation and export; 69 automated tests.

**Français**
- **Écrire avec l'IA (locale)** : une icône au-dessus de la zone de texte ouvre une fenêtre pour décrire un récit ou un dialogue ; une IA légère (Qwen3 4B Instruct, Apache 2.0, français et anglais, lancée par llama.cpp avec Vulkan) l'écrit avec vos balises `[Voix]` et `[pause]`. Choisissez le type (dialogue ou récit), la langue, le ton (naturel, chaleureux, enjoué, dramatique, humoristique, calme), les voix et la **durée de lecture en minutes (de 15 secondes à 2 heures)**. Le nombre de mots vient du débit mesuré de la voix de synthèse (environ 185 mots par minute pour un dialogue vif, 158 pour un récit calme) ; au-delà d'environ 280 mots, le texte est d'abord planifié puis écrit par parties, chacune recevant le plan et la fin de la précédente, pour qu'un podcast d'une heure reste cohérent. Le texte déjà écrit reste visible si vous annulez. Mesuré : 60 minutes demandées, 62,5 minutes lues (11 350 mots, 40 parties, écrites en moins de 5 minutes). Installation depuis Paramètres > Modèles (moteur 37 Mo et modèle 2,4 Go, SHA-256 vérifié) ; le serveur ne tourne que le temps d'une demande, sur 127.0.0.1. Ligne de commande : `voiceclone-server write`.
- **Pauses et intonation dans les textes écrits** : l'IA ajoute des `[pause 0.5s]`, `[pause 1s]` et `[pause 2s]`, et écrit avec la ponctuation et les interjections qui pilotent l'intonation de la voix (mesuré : un texte vivant donne 8 à 13 demi-tons d'amplitude de hauteur, un texte plat environ 5). Les dialogues sont contrôlés pour que chaque ligne ait sa balise de voix (une nouvelle tentative sinon).
- **Version phonétique** : un interrupteur « Original | Phonétique » en haut à droite de la zone de texte réécrit un texte français comme un francophone le dit : une soixantaine de mots anglais ou techniques respelés (« cloud » -> « claoude »), sigles épelés (« GPU » -> « gé pé u »), nombres en lettres. Les balises ne sont pas touchées, votre dictionnaire passe en premier, chaque version reste modifiable.
- **Dictionnaire de prononciation et nombres en lettres** (nouvel onglet des Paramètres) : remplacements appliqués avant la synthèse, et nombres (français et anglais : entiers, décimaux, %, euros, dollars) écrits en toutes lettres. Le texte affiché, l'historique et les sous-titres gardent l'écriture d'origine.
- **Transcription automatique (Whisper, en local)** : bouton « Transcrire » sur chaque échantillon ; whisper.cpp et le modèle small (190 Mo) s'installent depuis Paramètres > Modèles, SHA-256 vérifié. Ligne de commande : `voiceclone-server transcribe`.
- **Sous-titres et pistes par voix** : chaque nouvelle génération garde sa chronologie ; « SRT » enregistre les sous-titres (un par phrase) et « Pistes » (textes à plusieurs voix) écrit un WAV par voix de même durée, plus les sous-titres.
- **Estimations sous la zone de texte** : caractères, mots, durée du dialogue et temps de génération, calibrés sur votre dernière génération ; la voix n'est plus affichée quand le texte contient des balises de voix.
- En coulisses : nouveaux modules de transcription, d'écriture, de prononciation et d'export ; 69 tests automatiques.

## 0.2.1 - 2026-11-12

**English**
- The browser's right-click menu (Print, Save as, More tools...) no longer appears in the app. It stays in text fields (cut and paste) and on selected text (copy).

**Français**
- Le menu clic droit du navigateur (Imprimer, Enregistrer sous, Outils supplémentaires...) ne s'affiche plus dans l'application. Il reste dans les champs de saisie (couper, coller) et sur du texte sélectionné (copier).

## 0.2.0 - 2026-11-12

**English**
- **Voice quality assistant**: under each sample, pitch, peak and signal/noise measures, and advice when a sample is too short, clipping, too quiet, noisy, has no transcript or a transcript that does not fit, or when the samples of one voice come from different people (pitch gap). Command line: `voiceclone-server voice-check <name>`.
- **Export and import of voices** (Settings > Voices): a voice is exported as a folder (samples and transcripts) in the program's `Voix` subfolder; the import adds the voices found there, leaves existing ones untouched and reports unreadable ones without stopping. Command line: `export-voice <name> [folder]`, `import-voices [folder]`.
- **One-click update**: "Install the update" downloads the release archive, checks its SHA-256 against the hash published by GitHub (no hash, no automatic install), unpacks it safely, then a script replaces the program files after it closes and restarts it. The `data`, `Audios` and `Voix` folders and the `portable` file are never touched.
- **Settings in tabs**, with a layout for each theme, and confirmations in a "VoiceClone says" box instead of the browser's dialog. New banner image.

**Français**
- **Assistant de qualité des voix** : sous chaque échantillon, mesures de hauteur, de crête et d'écart signal/bruit, et conseils quand un échantillon est trop court, sature, est trop faible, bruité, sans transcription ou avec une transcription qui ne correspond pas, ou quand les échantillons d'une voix viennent de personnes différentes (écart de hauteur). Ligne de commande : `voiceclone-server voice-check <nom>`.
- **Export et import des voix** (Paramètres > Voix) : une voix est exportée sous forme de dossier (échantillons et transcriptions) dans le sous-dossier `Voix` du programme ; l'import ajoute les voix qui s'y trouvent, laisse les existantes intactes et signale les illisibles sans s'arrêter. Ligne de commande : `export-voice <nom> [dossier]`, `import-voices [dossier]`.
- **Mise à jour en un clic** : « Installer la mise à jour » télécharge l'archive de la release, vérifie son SHA-256 avec l'empreinte publiée par GitHub (pas d'empreinte, pas d'installation automatique), la décompresse en sécurité, puis un script remplace les fichiers du programme après sa fermeture et le relance. Les dossiers `data`, `Audios` et `Voix` et le fichier `portable` ne sont jamais touchés.
- **Paramètres en onglets**, avec une disposition par thème, et confirmations dans une boîte « VoiceClone indique » au lieu de la boîte du navigateur. Nouvelle image d'en-tête.

## 0.1.9 - 2026-11-11

**English**
- **Delete all generated audios**: a trash icon in the Generations header, with a confirmation that shows the number of audios (history and files, enhanced versions included).
- **"multiple" label**: a generation spoken by several voices is labelled "Voice: multiple" instead of the name of one voice.
- **Transcript check**: a sample whose transcript does not fit the length of its audio (about 7 to 30 characters per second is expected) is flagged in the samples panel and ignored for cloning (timbre only), with a warning after the generation. Such a transcript made voices drift and read the wrong text. Chinese, Japanese and Korean are not checked.
- New banner image in the README.

**Français**
- **Vider tous les audios générés** : une icône corbeille dans l'en-tête des Générations, avec une confirmation qui indique le nombre d'audios (historique et fichiers, versions améliorées comprises).
- **Étiquette « multiple »** : une génération dite par plusieurs voix est étiquetée « Voix : multiple » au lieu du nom d'une seule voix.
- **Contrôle des transcriptions** : un échantillon dont la transcription ne correspond pas à la durée de son audio (environ 7 à 30 caractères par seconde attendus) est signalé dans le panneau des échantillons et ignoré pour le clonage (timbre seul), avec un avertissement après la génération. Une telle transcription faisait dériver les voix, qui lisaient un autre texte. Le chinois, le japonais et le coréen ne sont pas contrôlés.
- Nouvelle image d'en-tête dans le README.

## 0.1.8 - 2026-11-11

**English**
- Fix: the voice colours (text, avatars) did not show in the app window, because its security policy blocks inline styles; the hue is now set through the CSS object model.

**Français**
- Correction : les couleurs des voix (texte, avatars) ne s'affichaient pas dans la fenêtre de l'application, dont la politique de sécurité bloque les styles en ligne ; la teinte est maintenant posée par le modèle objet CSS.

## 0.1.7 - 2026-11-11

**English**
- **A colour per voice**: each voice has its own colour (avatar, tag button, voice label in the list), and the text box repaints every part of the text in the colour of the voice that will speak it. Tags are bold, `[pause]` is grey italic, an unknown tag is underlined in red. Lightness and saturation follow the theme, so the colours stay readable in all four themes.

**Français**
- **Une couleur par voix** : chaque voix a sa couleur (avatar, bouton de balise, étiquette de voix dans la liste), et la zone de texte repeint chaque partie du texte avec la couleur de la voix qui la dira. Les balises sont en gras, `[pause]` en italique gris, une balise inconnue est soulignée en rouge. La clarté et la saturation suivent le thème : les couleurs restent lisibles dans les quatre thèmes.

## 0.1.6 - 2026-11-11

**English**
- The version number is shown in the title bar, next to the program name ("VoiceClone 0.1.6").

**Français**
- Le numéro de version s'affiche dans la barre de titre, à côté du nom du programme (« VoiceClone 0.1.6 »).

## 0.1.5 - 2026-11-11

**English**
- **Unheard generations are highlighted** in the list (accent border and a "New" badge) until you play them. Generations that already existed count as heard.
- **Exact pauses**: the silence the model leaves at the end of each piece is trimmed, so `[pause 2s]` gives a 2 second gap instead of 2 seconds on top of the model's own silence (which could hide the pause). Pieces of the same voice are joined with 0.3 s.

**Français**
- **Les générations non écoutées sont mises en surbrillance** dans la liste (bordure de couleur et pastille « Nouveau ») jusqu'à leur première lecture. Les générations déjà présentes comptent comme écoutées.
- **Pauses exactes** : le silence que le modèle laisse à la fin de chaque morceau est retiré, donc `[pause 2s]` donne bien 2 secondes de silence et non 2 secondes en plus de celui du modèle (qui pouvait masquer la pause). Les morceaux de la même voix sont raccordés avec 0,3 s.

## 0.1.4 - 2026-11-11

**English**
- **Tags in the text**: buttons above the text box insert at the cursor `[pause]` (1 second; `[pause 2.5s]` sets the length) and one `[VoiceName]` tag per voice. The text after a voice tag is spoken with that voice and everything is merged in order: dialogues with several voices in a single long text. Unknown tags are an error (never read aloud by surprise).
- **Long texts**: generated in pieces of 30 seconds at most (a piece that comes out longer is cut in two and regenerated), then merged into one file.
- The cloning model understands no emotion tag, so none is offered: for another tone, record a voice in that tone and use its tag.
- Works the same through the MCP `speak` tool and the command line.

**Français**
- **Balises dans le texte** : des boutons au-dessus de la zone de texte insèrent au curseur `[pause]` (1 seconde ; `[pause 2.5s]` règle la durée) et une balise `[NomDeVoix]` par voix. Le texte qui suit une balise de voix est dit avec cette voix et tout est fusionné dans l'ordre : dialogues à plusieurs voix dans un seul long texte. Une balise inconnue est une erreur (jamais lue à voix haute par surprise).
- **Longs textes** : générés en morceaux de 30 secondes au plus (un morceau plus long est coupé en deux et régénéré), puis fusionnés en un seul fichier.
- Le modèle de clonage ne comprend aucune balise d'émotion, donc aucune n'est proposée : pour un autre ton, enregistrez une voix sur ce ton et utilisez sa balise.
- Fonctionne aussi avec l'outil MCP `speak` et la ligne de commande.

## 0.1.3 - 2026-11-11

**English**
- **Audios folder**: every generated audio (window, MCP, command line) is now saved in the `Audios` subfolder next to the program, with a readable name taken from the text (never replacing an existing file). Settings shows the path and a button to open it. The command line no longer writes to Downloads by default.
- **Zen voice included in the compiled archives**: `Voix\Zen` is imported at first launch (once). The source repository and its source archives contain no voice. New command `voiceclone-server.exe export-voice <name> <folder>`.

**Français**
- **Dossier Audios** : tous les audios générés (fenêtre, MCP, ligne de commande) sont enregistrés dans le sous-dossier `Audios` à côté du programme, avec un nom lisible tiré du texte (sans jamais remplacer un fichier existant). Les Paramètres montrent le chemin et un bouton pour l'ouvrir. La ligne de commande n'écrit plus dans Téléchargements par défaut.
- **Voix de Zen dans les archives compilées** : `Voix\Zen` est importée au premier lancement (une seule fois). Le dépôt source et ses archives ne contiennent aucune voix. Nouvelle commande `voiceclone-server.exe export-voice <nom> <dossier>`.

## 0.1.2 - 2026-11-11

**English**
- **Quick command line**: `voiceclone-server.exe speak "text" --lang en --quality enhanced --voice Zen` generates an audio file and prints its path. Options: language (`fr`, `en`, `de`, `es`, `it`, `pt`, `ja`, `ko`, `zh`, `ru`), quality (`standard` or `enhanced`), voice, text (or standard input), destination (default: the Downloads folder; an existing file is never replaced unless you name it). It uses the running server when there is one, otherwise it loads the model for that single generation.
- **Settings > Connect an AI or a script**: the MCP declaration, the Claude Code command, how to start the server version, the command-line examples (PowerShell and Command Prompt) and complete instructions for an AI or a skill, each with a Copy button. The paths are those of the installation, wherever it is.
- **One archive only**: `voiceclone-server.exe` now ships in the same folder as `VoiceClone.exe` in `VoiceClone-<version>-windows-x64.zip`; the separate server-only archive is gone.

**Français**
- **Ligne de commande rapide** : `voiceclone-server.exe speak "texte" --lang fr --quality ameliore --voice Zen` génère un fichier audio et affiche son chemin. Options : langue (`fr`, `en`, `de`, `es`, `it`, `pt`, `ja`, `ko`, `zh`, `ru`), qualité (`standard` ou `enhanced`/`ameliore`), voix, texte (ou entrée standard), destination (défaut : le dossier Téléchargements ; un fichier existant n'est jamais remplacé sauf si vous le nommez). Elle utilise le serveur s'il tourne déjà, sinon charge le modèle pour cette seule génération.
- **Paramètres > Connecter une IA ou un script** : la déclaration MCP, la commande de Claude Code, le lancement de la version serveur, les exemples de ligne de commande (PowerShell et Invite de commandes) et des instructions complètes pour une IA ou un skill, chacun avec un bouton Copier. Les chemins sont ceux de l'installation, où qu'elle soit.
- **Une seule archive** : `voiceclone-server.exe` est maintenant dans le même dossier que `VoiceClone.exe` dans `VoiceClone-<version>-windows-x64.zip` ; l'archive « serveur seul » séparée n'existe plus.

## 0.1.1 - 2026-11-11

**English**
- **English and French interface.** Choose the language in Settings; it also applies to error messages and to the headless server (the choice is saved).
- **Update check.** VoiceClone looks for a newer release on GitHub (once a day at startup, or on demand; it can be turned off), shows a badge and the release notes, and opens the release page. One request, no data sent.
- **Components and tools** (Settings): shows what is present or missing (Vulkan, CUDA, MP3/LAME) and installs what is missing from the official sources: Vulkan runtime from LunarG (SHA-256 hash and signature checked, Windows asks for permission), CUDA 12 libraries from NVIDIA (SHA-256 from NVIDIA's manifest). LAME is built in. CUDA support itself is not shipped yet and was not tested on an NVIDIA card.
- **Standalone builds.** The archives now include the Visual C++ runtimes (checked with `scripts/check-deps.ps1`), so nothing needs installing. New *portable mode* (an empty file named `portable` next to the program keeps all data in a `data` folder). New **server-only archive** (`VoiceClone-Server-…zip`): the MCP connector without a window and without WebView2.
- Release tooling: `scripts/bump-version.ps1` (rule: 0.1.9 → 0.2.0), `scripts/release.ps1` (builds, checks, publishes both archives), `scripts/check-i18n.mjs`.
- Bilingual README with a donation link.

**Français**
- **Interface en anglais et en français.** La langue se choisit dans Paramètres ; elle s'applique aussi aux messages d'erreur et à la version serveur (le choix est enregistré).
- **Détection des mises à jour.** VoiceClone cherche une release plus récente sur GitHub (une fois par jour au démarrage, ou à la demande ; désactivable), affiche un badge et les notes de version, et ouvre la page de la release. Une seule requête, aucune donnée envoyée.
- **Composants et outils** (Paramètres) : indique ce qui est présent ou manquant (Vulkan, CUDA, MP3/LAME) et installe ce qui manque depuis les sources officielles : runtime Vulkan de LunarG (empreinte SHA-256 et signature vérifiées, Windows demande l'autorisation), bibliothèques CUDA 12 de NVIDIA (SHA-256 du manifeste NVIDIA). LAME est intégré. Le module CUDA lui-même n'est pas encore fourni et n'a pas été testé sur une carte NVIDIA.
- **Versions autonomes.** Les archives incluent maintenant les runtimes Visual C++ (contrôlés par `scripts/check-deps.ps1`) : rien à installer. Nouveau *mode portable* (un fichier vide nommé `portable` à côté du programme garde toutes les données dans un dossier `data`). Nouvelle **archive serveur seul** (`VoiceClone-Server-….zip`) : le connecteur MCP sans fenêtre et sans WebView2.
- Outils de publication : `scripts/bump-version.ps1` (règle : 0.1.9 → 0.2.0), `scripts/release.ps1` (compile, contrôle, publie les deux archives), `scripts/check-i18n.mjs`.
- README bilingue avec lien de soutien.

## 0.1.0 - 2026-11-11

**English**
- First release: local voice cloning and audio generation with Qwen3-TTS (qwentts.cpp), as a Tauri app and as a headless MCP server for Claude Code.
- Voices from samples recorded with the microphone or imported (no length limit), with transcripts.
- GPU computing through Vulkan (tested on an AMD RX 6700 XT), automatic device detection with fallback to the processor; CUDA path written but untested.
- Voice enhancement (equalizer + normalized volume), WAV and MP3 export with a save dialog, waveforms, copy text, four interface themes, model manager (download, switch, unload).
- MCP tools `speak` (with `enhanced`), `list_profiles`, `list_generations`.

**Français**
- Première version : clonage de voix et génération d'audio en local avec Qwen3-TTS (qwentts.cpp), en application Tauri et en serveur MCP sans fenêtre pour Claude Code.
- Voix à partir d'échantillons enregistrés au micro ou importés (sans limite de durée), avec transcriptions.
- Calcul sur GPU via Vulkan (testé sur une AMD RX 6700 XT), détection automatique avec repli sur le processeur ; chemin CUDA écrit mais non testé.
- Amélioration de la voix (égaliseur + volume normalisé), export WAV et MP3 avec boîte « Enregistrer sous », formes d'onde, copie du texte, quatre thèmes, gestionnaire de modèles (téléchargement, choix, déchargement).
- Outils MCP `speak` (avec `enhanced`), `list_profiles`, `list_generations`.
