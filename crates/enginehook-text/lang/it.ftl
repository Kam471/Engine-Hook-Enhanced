### EngineHook: Italiano (it). The source of every text is en.ftl; docs/translating.md says how
### this file is written, checked and tried. Not checked by a native speaker yet.

## Words used in many places

common-on = Attivo
common-off = Disattivo
common-default = Predefinito
common-custom = Personalizzato

## The interface language (this setting)

f10-interface-language = Lingua del menu
f10-interface-language-about = Lingua di questo menu; il gioco ha la sua

## F10: head, pages and the keys at the bottom

f10-tab-graphics = Grafica
f10-tab-advanced = Avanzate
f10-tab-display = Schermo
f10-tab-overlay = Overlay
f10-tab-game = Gioco
f10-tab-achievements = Obiettivi
f10-close = Chiudi
f10-warning = Sperimentale: possono far chiudere il gioco, rovinare l'immagine o rallentarlo. Cambiane una alla volta.
f10-experimental = Sperimentale: è testato solo il profilo { $preset }
f10-experimental-now =
    { $count ->
        [0] Ora: come testato
        [one] Ora: { $count } impostazione diversa
       *[other] Ora: { $count } impostazioni diverse
    }
f10-tried-tested = Testato
f10-tried-experimental = Sperimentale
f10-tried-as = Come { $preset }
f10-note-game = Queste prevalgono su ciò che ricorda un salvataggio

f10-key-up-down = Su Giù
f10-key-left-right = Sinistra Destra
f10-key-enter = Invio
f10-key-del = Canc
f10-key-tab = Tab
f10-key-shift-up-down = Maiusc + Su Giù
f10-key-esc = Esc
f10-does-choose = scegli
f10-does-change = cambia
f10-does-default = predefinito
f10-does-next-page = pagina dopo
f10-does-next-group = gruppo dopo
f10-does-close = chiudi
f10-pad-dpad = Croce direz.
f10-pad-a = A, Croce
f10-pad-x = X, Quadrato
f10-pad-shoulders = LB RB, L1 R1
f10-pad-triggers = LT RT, L2 R2
f10-pad-b = B, Cerchio
f10-does-choose-change = scegli, cambia
f10-does-press = premi
f10-does-page = pagina
f10-does-group = gruppo
f10-saved-on-closing = Salvato alla chiusura

## F10: what a row shows

f10-mark-now = Subito
f10-mark-pause = Breve pausa
f10-mark-next-start = Prossimo avvio
f10-mark-not-used = Non ancora usato
f10-mark-locked = Bloccato
f10-mark-no-effect = Nessun effetto
f10-mark-not-available = Non disponibile
f10-mark-part-pause = In parte dopo una breve pausa
f10-mark-part-next-start = In parte al prossimo avvio
f10-reset = Ripristina
f10-show = Mostra
f10-hide = Nascondi
f10-default-is = Predefinito: { $value }
f10-now-is = Ora: { $value }
f10-go-to = Vai a { $setting }
f10-risk-is = Rischio: { $risk }
f10-in-game-code = Nel codice del gioco: { $section }
f10-section-video = Video
f10-section-graphics = Grafica
f10-section-advanced-graphics = Grafica avanzata
f10-value-another = un altro valore
f10-value-not-read = non ancora letto
f10-value-with-note = { $value } ({ $note })
f10-note-default = predefinito
f10-note-beyond = oltre
f10-note-none = nessuno

f10-applies-now = Si applica subito
f10-applies-part-pause = Si applica subito, in parte dopo una breve pausa
f10-applies-part-next-start = Si applica subito, in parte al prossimo avvio del gioco
f10-applies-pause = Si applica dopo una breve pausa: il gioco reimposta la grafica
f10-applies-next-start = Si applica al prossimo avvio del gioco
f10-applies-not-used = Salvato, ma non ancora usato da questa versione

f10-only-with-fsr4 = Solo con l'upscaler FSR 4
f10-only-with-taa = Solo con AA temporale e senza upscaler
f10-only-with-first-person = Solo con la visuale in prima persona attiva
f10-no-shading-rate = Questa scheda grafica non ha il variable rate shading
f10-no-fsr4 = FSR 4 non disponibile su questa scheda
f10-own-refused = Il tuo upscaler non si è avviato, vedi il log

## F10: buttons that are no setting

f10-give-back = Ripristina tutte le impostazioni grafiche
f10-give-back-about = Ogni impostazione grafica torna al valore predefinito, anche quelle avanzate
f10-reset-advanced = Ripristina le impostazioni avanzate
f10-reset-advanced-about = Le impostazioni di questa pagina tornano ai valori predefiniti
f10-unsupported = Senza effetto o in dubbio
f10-unsupported-about = Ciò che il gioco non legge, ciò che è in dubbio e ciò che decide un'altra riga
f10-unsupported-count = Senza effetto o in dubbio ({ $count })
f10-unsupported-short = Senza effetto
f10-window-mode = Modalità finestra
f10-window-mode-about = In finestra, o senza bordi su tutto lo schermo, fino alla chiusura
f10-to-full-screen = Passa a schermo intero
f10-to-window = Passa alla finestra
f10-press-again = Premi di nuovo per farlo
f10-profile-note = Risoluzione e limite di frame restano come sono
f10-preset-note = Sperimentale: i livelli delle due pagine

## F10: the line at the bottom when something went wrong

f10-status-file-unused = { $file }: { $error } (valori predefiniti in uso)
f10-status-line-unused = { $file }: { $error } (riga non usata)
f10-status-not-saved = non salvato: { $error }
f10-status-not-applied = Non applicato: { $why } ({ $name })
f10-status-graphics-refused = impostazioni grafiche non applicate: { $name }
f10-status-hdr-changed = L'HDR dello schermo è cambiato: il gioco lo segue dal prossimo avvio
f10-scaling = Rendering { $render } -> Uscita { $output } ({ $how })
f10-scaling-native = nativa
f10-scaling-by = { $name }, { $percent } %
f10-scaling-by-active = { $name }, { $percent } %; attivo { $active }
f10-scaling-own = il tuo upscaler

## F10: the headings of the graphics settings

f10-group-audio = Audio
f10-group-distances = Distanze e texture
f10-group-light = Luci e ombre
f10-group-water = Acqua e riflessi
f10-group-people = Persone e telecamera
f10-group-behaviour = IA e fisica
f10-group-system = Scheda video e schermo
f10-group-screen-effects = Effetti a schermo

## F10: the port's own settings

f10-fps-cap = Limite di frame
f10-fps-cap-about = Massimo di frame al secondo; Auto segue il monitor
f10-fps-uncapped = Senza limite
f10-present = Presentazione
f10-present-about = Senza V-sync: ritardo minimo; tearing su un monitor senza VRR
f10-present-without-vsync = Senza V-sync (VRR)
f10-present-vsync = V-sync
f10-output = Risoluzione di uscita
f10-output-about = Dimensione dell'immagine che vedi; 5120 x 2880 richiede un upscaler
f10-upscaler = Upscaler
f10-upscaler-native = Disattivo (nativa)
f10-upscaler-native-about = Nessun upscaling, fino a 3840 x 2160: il rendering è alla risoluzione di uscita
f10-upscaler-rockstar = Rockstar (del gioco)
f10-upscaler-rockstar-about = L'upscaler TAA del gioco: scena a 2/3, TAA fino all'uscita
f10-upscaler-fsr4-about = AMD FSR 4 al posto del TAA del gioco, alla scala di rendering
f10-upscaler-own = Il tuo upscaler
f10-upscaler-own-about = L'upscaler che hai installato, al posto del TAA del gioco
f10-upscaler-own-model = Il tuo upscaler sceglie da sé il modello: lascia Auto
f10-render-scale = Scala di rendering
f10-render-scale-about = Quota della risoluzione di uscita che FSR 4 calcola; più bassa è più veloce
f10-scale-native = 100 % (nativa)
f10-scale-game = 67 % (quella del gioco)
f10-scale-100 = 100 %
f10-scale-77 = 77 % (Ultra qualità)
f10-scale-67 = 67 % (Qualità)
f10-scale-59 = 59 % (Bilanciato)
f10-scale-50 = 50 % (Prestazioni)
f10-fsr4-model = Modello di FSR 4
f10-fsr4-model-about = Auto lascia ad AMD la scelta del modello adatto alla scheda grafica
f10-auto = Auto
f10-auto-amd = Auto (AMD)
f10-language = Lingua
f10-language-about = Lingua dei testi e dei menu del gioco
f10-language-auto = Auto (Windows)
f10-subtitles = Sottotitoli
f10-subtitles-about = Ciò che dicono i personaggi, come testo
f10-anti-lag-about = Solo AMD: meno ritardo dei comandi quando il limite è la scheda grafica
f10-first-person = Visuale in prima persona
f10-first-person-about = Attivo: un tasto la attiva, B se non ne hai scelto un altro
f10-first-person-fov = Campo visivo in prima persona
f10-first-person-fov-about = Quanto vedi ai lati a piedi; i mirini non cambiano
f10-fov-game = Quello del gioco
f10-fov-degrees = { $degrees } gradi
f10-perf-overlay = Overlay delle prestazioni
f10-perf-overlay-about = Compatto aggiunge tempo del frame e 1% low; Completo, carico e memoria
f10-perf-fps = Solo FPS
f10-perf-compact = Compatto
f10-perf-full = Completo
f10-text-size = Dimensione del testo
f10-text-size-about = Dimensione del testo nel menu
f10-size-small = Piccolo
f10-size-medium = Medio
f10-size-large = Grande
f10-counter-corner = Posizione del contatore
f10-counter-corner-about = L'angolo dello schermo per il contatore e i suoi avvisi
f10-corner-top-left = In alto a sinistra
f10-corner-top-right = In alto a destra
f10-corner-bottom-left = In basso a sinistra
f10-corner-bottom-right = In basso a destra
f10-counter-size = Dimensione del contatore
f10-counter-size-about = Dimensione del contatore e dei suoi avvisi; segue l'altezza dello schermo
f10-preset = Tutti i livelli di qualità
f10-preset-about = Sperimentale: i livelli principali delle due pagine
f10-profile = Profilo console
f10-profile-about = Grafica come su quella console; risoluzione e limite di frame restano
f10-low-memory = Poca memoria video
f10-low-memory-about = Per GPU da 8 GB: ombre dei lampioni e specchi meno nitidi, meno VRAM
f10-texture-detail = Dettaglio delle texture
f10-texture-detail-about = Quanto presto le texture si ammorbidiscono con la distanza
f10-grass-distance = Distanza dell'erba
f10-grass-distance-about = Dove finisce l'erba
f10-world-distances = Terreno e dintorni
f10-world-distances-about = Dove terreno e dintorni passano a modelli più semplici

f10-effect-depth-of-field = Profondità di campo
f10-effect-depth-of-field-about = Sfocatura di ciò che è fuori fuoco, anche nei filmati
f10-effect-vignette = Vignettatura
f10-effect-vignette-about = Angoli più scuri sempre
f10-effect-dark-edges = Bordi scuri dello schermo
f10-effect-dark-edges-about = Una sfumatura scura lungo i bordi, oltre alla vignettatura
f10-effect-heat-haze = Foschia di calore
f10-effect-heat-haze-about = L'aria che tremola sopra il calore; nebbia e luce restano
f10-effect-aim-vignette = Vignettatura in mira
f10-effect-aim-vignette-about = Angoli più scuri mentre miri o ti muovi in fretta

## F10: values of the game's graphics settings

f10-level-low = Basso
f10-level-medium = Medio
f10-level-high = Alto
f10-level-ultra = Ultra
f10-value-reduced = Ridotto
f10-value-full = Intero
f10-value-half = Metà
f10-value-between = A metà
f10-value-quarter = Un quarto
f10-value-eighth = Un ottavo
f10-value-normal = Normale
f10-value-double = Doppio

## F10: why a row of the game's settings is not an ordinary one

f10-state-unread = Nessun effetto trovato: nulla nel gioco la legge
f10-state-reset-only = Nessun effetto trovato: un cambio causa solo un reset dei frame
f10-state-unseen = Nessun effetto visibile conosciuto
f10-risk-may-crash = Può mandare in crash il gioco
f10-risk-beyond = I valori «oltre» sono fuori dall'intervallo del menu del gioco
f10-state-set-by-output = Deciso da Risoluzione di uscita
f10-state-port-chooses = Lo sceglie il port con le proprie impostazioni dello schermo

f10-cost-gpu = Più alto costa più tempo di GPU
f10-cost-memory = Più alto occupa più memoria video
f10-cost-both = Più alto costa tempo di GPU e memoria video
f10-cost-processor = Più basso dà meno lavoro al processore
f10-cost-on-gpu = Acceso costa tempo di GPU
f10-cost-on-both = Acceso costa tempo di GPU e memoria video
f10-cost-on-processor = Acceso dà meno lavoro al processore
f10-cost-fewer = Più alto disegna meno e risparmia tempo di GPU
f10-cost-lower-gpu = Più basso costa più tempo di GPU
f10-cost-full-memory = Intero occupa più memoria video
f10-cost-full-gpu = Intero costa più tempo di GPU di tutti
f10-cost-darker = Più alto le rende più scure
f10-cost-blur = Più alto sfoca di più
f10-cost-draw-distance = Più basso è più veloce e libera fino a circa 390 MB di memoria video
f10-cost-sun = Ultra costa più tempo di GPU; Medio il meno, non Basso
f10-cost-strength = 0 la spegne; gli altri costano lo stesso tempo di GPU
f10-cost-upgrades = Più alto: nitide prima, ma un frame può durare di più
f10-cost-rt-structure = Basso libera circa 120 MB, ma nella nostra prova era più lento
f10-cost-shading = Acceso risparmia da 0,1 a 0,6 ms a frame
f10-cost-triple = Acceso occupa 63 MB in più in 4K; nessun guadagno visto
f10-cost-grass = Più vicino risparmia GPU: da 0,1 a 0,2 ms con la riga dopo
f10-cost-nearer = Più vicino risparmia tempo di GPU
f10-cost-texture-detail = 50 % libera circa 245 MB di memoria video

## Names of techniques (LOD, BVH, RT, TAA, MSAA, FSR) stay as they are.

f10-knob-ambient-lighting = Illuminazione ambientale
f10-knob-ambient-lighting-about = Ombra morbida negli angoli e dove le cose si toccano

f10-knob-sun-cascades = Ombre del sole
f10-knob-sun-cascades-about = Quanto sono nitide le ombre del sole

f10-knob-global-illumination = Illuminazione globale
f10-knob-global-illumination-about = Luce che rimbalza sulle cose, e riflessi

f10-knob-hair = Capelli
f10-knob-hair-about = Ciocche di capelli; si vede con molti capelli da vicino

f10-knob-lighting = Illuminazione
f10-knob-lighting-about = Basso spegne alcune parti della luce

f10-knob-local-light-maps = Ombre delle luci locali
f10-knob-local-light-maps-about = Quanto sono nitide le ombre dei lampioni

f10-knob-planar-reflections = Specchi
f10-knob-planar-reflections-about = Qualità degli specchi; si vede solo con uno specchio davanti

f10-knob-particles = Particelle
f10-knob-particles-about = Fumo, scintille e fuoco

f10-knob-reflections = Riflessi
f10-knob-reflections-about = Mappe dei riflessi: Basso 128 px, Alto 256 px

f10-knob-taa = AA temporale
f10-knob-taa-about = Smussa i bordi su più frame; spento li lascia seghettati

f10-knob-tessellation = Tassellazione
f10-knob-tessellation-about = Rilievo di terreni e muri irregolari; si vede da vicino

f10-knob-decals = Decalcomanie
f10-knob-decals-about = Da che distanza compaiono i segni nuovi, come i fori di proiettile

f10-knob-particle-lighting = Illuminazione delle particelle
f10-knob-particle-lighting-about = Come fumo, scintille e polvere prendono la luce

f10-knob-scattering-volume = Volume di diffusione
f10-knob-scattering-volume-about = Diffusione della luce nell'aria

f10-knob-terrain = Terreno
f10-knob-terrain-about = Nitidezza del terreno; si vede muovendosi in fretta

f10-knob-terrain-sun-maps = Ombre del terreno
f10-knob-terrain-sun-maps-about = Ombre proiettate dal terreno

f10-knob-trees = Alberi
f10-knob-trees-about = Alberi nel vento e nei riflessi; si vede in movimento

f10-knob-imposters = Impostori
f10-knob-imposters-about = Nitidezza delle sagome piatte delle cose lontane

f10-knob-volumetrics-lighting = Illuminazione volumetrica
f10-knob-volumetrics-lighting-about = Quanto è fine la luce che attraversa la nebbia

f10-knob-volumetrics-raymarch = Raymarch volumetrico
f10-knob-volumetrics-raymarch-about = Quanto sono morbidi la nebbia e i raggi di luce

f10-knob-water-lighting = Illuminazione dell'acqua
f10-knob-water-lighting-about = Come è illuminata l'acqua

f10-knob-water-reflections = Riflessi sull'acqua
f10-knob-water-reflections-about = Riflessi sull'acqua

f10-knob-water-refraction = Rifrazione dell'acqua
f10-knob-water-refraction-about = Ciò che si vede attraverso l'acqua

f10-knob-water-simulation = Simulazione dell'acqua
f10-knob-water-simulation-about = Quanto è fine il moto dell'acqua: onde e increspature

f10-knob-water-tessellation = Tassellazione dell'acqua
f10-knob-water-tessellation-about = Quanto è fine la forma della superficie dell'acqua
f10-knob-water-tessellation-risk = Ultra è fuori dall'intervallo del menu del gioco

f10-knob-rt-structure = Struttura RT (BVH)
f10-knob-rt-structure-about = Quanto finemente il ray tracing vede il mondo

f10-knob-rt-sun = Qualità RT del sole
f10-knob-rt-sun-about = Sopra Basso le ombre del sole sono in ray tracing

f10-knob-alpha-transmission = Luce attraverso il fogliame
f10-knob-alpha-transmission-about = Luce attraverso il fogliame; Basso la salta sulle cose piccole

f10-knob-hair-simulation = Simulazione dei capelli
f10-knob-hair-simulation-about = Movimento dei capelli; si vede solo quando si muovono

f10-knob-texture-streaming = Streaming delle texture
f10-knob-texture-streaming-about = Quanta memoria il gioco tiene per le texture

f10-knob-grass-sun-occlusion = Ombre dell'erba
f10-knob-grass-sun-occlusion-about = Ombre dell'erba; Basso non ne ha

f10-knob-draw-distance = Distanza di disegno (LOD)
f10-knob-draw-distance-about = Fin dove le cose tengono i modelli completi

f10-knob-texture-distance = Distanza delle texture
f10-knob-texture-distance-about = Fin dove le texture restano nitide

f10-knob-small-cull = Scarto degli oggetti piccoli
f10-knob-small-cull-about = Le cose più piccole non si disegnano; 0 disegna tutto

f10-knob-texture-upgrades = Migliorie texture/frame
f10-knob-texture-upgrades-about = Solo la velocità: quante texture migliorano in un frame

f10-knob-vehicle-detail-bias = Bias di dettaglio dei veicoli
f10-knob-vehicle-detail-bias-about = Quanto presto i veicoli passano a modelli più semplici

f10-knob-screen-space-sun = Occl. solare screen-space
f10-knob-screen-space-sun-about = Ombre di contatto sulle persone al sole, da 0 a 1

f10-knob-height-map-sun = Occl. solare height-map
f10-knob-height-map-sun-about = Ombre sul terreno lontano; si vede con il sole basso, da 0 a 1

f10-knob-tinted-alpha-occlusion = Occl. dei vetri colorati
f10-knob-tinted-alpha-occlusion-about = Ombre colorate del sole attraverso i vetri colorati

f10-knob-particle-occlusion = Occlusione solare particelle
f10-knob-particle-occlusion-about = Fumo e polvere fanno ombra al sole

f10-knob-variable-rate-shading = Variable rate shading
f10-knob-variable-rate-shading-about = Erba e altre cose sono disegnate in modo più grezzo
f10-knob-variable-rate-shading-risk = L'erba diventa più granulosa

f10-knob-skin-scattering = Luce nella pelle
f10-knob-skin-scattering-about = Luce morbida sotto la pelle; si vede da vicino

f10-knob-damage-models = Modelli danneggiati
f10-knob-damage-models-about = Modelli delle cose danneggiate; si vede solo sui danni

f10-knob-decoration-size = Dimensione del target decorazioni
f10-knob-decoration-size-about = Nitidezza di tatuaggi e sangue sulle persone; si vede da vicino

f10-knob-deep-surface = Superfici profonde
f10-knob-deep-surface-about = Terreno che cede, come sabbia e fango

f10-knob-hair-memory = Memoria dei capelli
f10-knob-hair-memory-about = Memoria video riservata ai capelli: da circa 47 a 126 MB

f10-knob-motion-blur = Motion blur
f10-knob-motion-blur-about = Sfocatura dei movimenti veloci; nulla se niente si muove

f10-knob-motion-blur-limit = Limite del motion blur
f10-knob-motion-blur-limit-about = La sfocatura più lunga; richiede Motion blur e movimento

f10-knob-motion-blur-strength = Intensità del motion blur
f10-knob-motion-blur-strength-about = Quanto è forte la sfocatura; richiede Motion blur e movimento

f10-knob-surface-relief = Rilievo delle superfici
f10-knob-surface-relief-about = Rilievo disegnato nelle superfici piatte (parallasse)

f10-knob-rt-local = Ombre RT delle lampade
f10-knob-rt-local-about = Sopra Basso le ombre dei lampioni sono in ray tracing

f10-knob-rt-far-lights = Ombre RT delle luci lontane
f10-knob-rt-far-lights-about = Ombre RT dei lampioni lontani; con RT del sole sopra Basso

f10-knob-see-through-shadows = Dimensione ombre trasparenti
f10-knob-see-through-shadows-about = Nitidezza delle ombre di vetri e tessuti

f10-knob-soft-shadows = Ombre morbide
f10-knob-soft-shadows-about = Quanto sono morbidi i bordi delle ombre del sole

f10-knob-sharpening = Nitidezza
f10-knob-sharpening-about = Quella del gioco; agisce solo con AA temporale e senza upscaler

f10-knob-reflection-samples = Campioni dei riflessi
f10-knob-reflection-samples-about = Campioni dei riflessi in screen-space

f10-knob-vehicle-textures = Texture dei veicoli
f10-knob-vehicle-textures-about = Dimensione massima delle texture dei veicoli

f10-knob-hd-vehicles = Veicoli in pieno dettaglio
f10-knob-hd-vehicles-about = Veicoli vicini in pieno dettaglio

f10-knob-fog-full-size = Nebbia senza limite di dimensione
f10-knob-fog-full-size-about = Nebbia a 1/2 della misura dell'immagine; spento: 3/8

f10-knob-water-reflection-width = Larghezza riflessi dell'acqua
f10-knob-water-reflection-width-about = Larghezza del target dei riflessi dell'acqua, in pixel

f10-knob-water-reflection-height = Altezza riflessi dell'acqua
f10-knob-water-reflection-height-about = Altezza del target dei riflessi dell'acqua, in pixel

f10-knob-water-screen-reflections = Riflessi screen-space dell'acqua
f10-knob-water-screen-reflections-about = Riflessi in screen-space sull'acqua

f10-knob-water-waves = Onde di superficie dell'acqua
f10-knob-water-waves-about = Quanto sono fini le onde sull'acqua

f10-knob-weapon-textures = Texture delle armi
f10-knob-weapon-textures-about = Dimensione massima delle texture delle armi

f10-knob-time-cycle = Qualità dell'ora del giorno
f10-knob-time-cycle-about = Un livello della luce e del meteo nel corso del giorno

f10-knob-mip-bias = Bias di nitidezza delle texture
f10-knob-mip-bias-about = Sotto 0 le texture sono più nitide e sfarfallano di più

f10-knob-texture-distance-near = Dist. texture, mat. fini
f10-knob-texture-distance-near-about = Distanza delle texture dei materiali marcati alti

f10-knob-texture-distance-medium = Dist. texture, mat. medi
f10-knob-texture-distance-medium-about = Distanza delle texture dei materiali marcati medi

f10-knob-texture-distance-low = Dist. texture, mat. semplici
f10-knob-texture-distance-low-about = Distanza delle texture dei materiali marcati bassi

f10-knob-texture-distance-buildings = Dist. texture, edifici
f10-knob-texture-distance-buildings-about = Distanza delle texture degli edifici

f10-knob-texture-distance-objects = Dist. texture, oggetti
f10-knob-texture-distance-objects-about = Distanza delle texture degli oggetti

f10-knob-texture-distance-hd = Dist. texture, modelli HD
f10-knob-texture-distance-hd-about = Distanza delle texture dei modelli in pieno dettaglio

f10-knob-texture-distance-orphan-hd = Dist. texture, HD isolati
f10-knob-texture-distance-orphan-hd-about = Distanza delle texture dei modelli HD senza modelli lontani

f10-knob-texture-distance-lod = Dist. texture, modelli lontani
f10-knob-texture-distance-lod-about = Distanza delle texture dei modelli lontani (LOD)

f10-knob-texture-distance-slod1 = Dist. texture, lontani 1
f10-knob-texture-distance-slod1-about = Distanza delle texture dei modelli più lontani, passo 1

f10-knob-texture-distance-slod2 = Dist. texture, lontani 2
f10-knob-texture-distance-slod2-about = Distanza delle texture dei modelli più lontani, passo 2

f10-knob-texture-distance-slod3 = Dist. texture, lontani 3
f10-knob-texture-distance-slod3-about = Distanza delle texture dei modelli più lontani, passo 3

f10-knob-texture-distance-slod4 = Dist. texture, lontani 4
f10-knob-texture-distance-slod4-about = Distanza delle texture dei modelli più lontani, passo 4

f10-knob-lens-flare-size = Dimensione dei lens flare
f10-knob-lens-flare-size-about = Dimensione a cui sono disegnati i lens flare

f10-knob-triple-buffering = Triplo buffer
f10-knob-triple-buffering-about = Il gioco usa a turno 3 immagini invece di 2

f10-knob-fullscreen-size = Risoluzione a schermo intero
f10-knob-fullscreen-size-about = Dimensione dell'immagine

f10-knob-frame-rate-limit = Limite di frame al secondo
f10-knob-frame-rate-limit-about = Massimo di frame al secondo
f10-knob-frame-rate-limit-state = Deciso da Limite di frame

f10-knob-vertical-sync = V-sync
f10-knob-vertical-sync-about = Attesa dello schermo
f10-knob-vertical-sync-state = Deciso da Presentazione

f10-knob-ui-overlay = Immagine separata dell'interfaccia
f10-knob-ui-overlay-about = L'interfaccia disegnata a una dimensione propria

f10-knob-ui-size = Risoluzione dell'interfaccia
f10-knob-ui-size-about = Dimensione a cui è disegnata l'interfaccia

f10-knob-windowed = In finestra
f10-knob-windowed-about = Finestra o schermo intero
f10-knob-windowed-state = Sempre una finestra, della dimensione di Risoluzione di uscita

f10-knob-windowed-size = Risoluzione della finestra
f10-knob-windowed-size-about = Dimensione della finestra

f10-knob-ai-behaviour = Comportamento dell'IA
f10-knob-ai-behaviour-about = Comportamento dei personaggi

f10-knob-ai-components = Componenti dell'IA
f10-knob-ai-components-about = Parti della mente dei personaggi

f10-knob-ai-motion = Movimento dell'IA
f10-knob-ai-motion-about = Quanto vicino deve stare la gente per muoversi in pieno dettaglio

f10-knob-ai-time-slices = Frequenza dell'IA
f10-knob-ai-time-slices-about = Quanto spesso pensa chi arriva: da 10 a 25 volte al secondo

f10-knob-audio-voices = Budget delle voci
f10-knob-audio-voices-about = Quanti suoni si sentono insieme

f10-knob-audio-ambisonics = Budget dell'ambiente surround
f10-knob-audio-ambisonics-about = Quanto suono d'ambiente si sente insieme

f10-knob-audio-groups = Gruppi di ambienti sonori
f10-knob-audio-groups-about = Quanti suoni hanno l'eco del proprio luogo

f10-knob-audio-metrics = Dettaglio dell'ambiente sonoro
f10-knob-audio-metrics-about = Quanto finemente è calcolata l'eco di un luogo

f10-knob-audio-slow-updates = Meno aggiornamenti dei suoni
f10-knob-audio-slow-updates-about = I suoni seguono meno spesso ciò che li fa

f10-knob-physics = Fisica
f10-knob-physics-about = Basso e Medio sono più semplici; l'immagine non cambia
f10-knob-physics-risk = Sotto Alto le cose possono muoversi in modo diverso

f10-knob-anisotropic-filtering = Filtro anisotropico
f10-knob-anisotropic-filtering-about = Nitidezza di strade e muri visti di sbieco

f10-knob-fsr-sharpening = Nitidezza di FSR 4
f10-knob-fsr-sharpening-about = Nitidezza che FSR 4 aggiunge alla sua immagine; 1 è la più forte

f10-knob-fur = Pelliccia
f10-knob-fur-about = Quanto è folto il pelo degli animali

f10-knob-people-textures = Texture delle persone
f10-knob-people-textures-about = Dimensione massima delle texture delle persone

f10-knob-people-prop-textures = Texture degli oggetti delle persone
f10-knob-people-prop-textures-about = Nitidezza di ciò che le persone portano addosso

f10-knob-rt-moving-things = Ombre RT in movimento
f10-knob-rt-moving-things-about = Cose in movimento nelle ombre RT delle lampade, di notte; l'RT resta attivo

f10-knob-long-shadows = Ombre lunghe
f10-knob-long-shadows-about = Ombre che arrivano più lontano

f10-knob-sharpening-strength = Intensità della nitidezza
f10-knob-sharpening-strength-about = Quanto è forte la nitidezza del gioco, da 0 a 1

f10-knob-map-smoothing = Smussatura dei bordi della mappa
f10-knob-map-smoothing-about = Smussatura dei bordi (MSAA) della mappa

f10-knob-graphics-card = Scheda grafica
f10-knob-graphics-card-about = La scheda con cui il gioco disegna

f10-knob-monitor = Monitor
f10-knob-monitor-about = Il monitor su cui il gioco si mostra

hud-real = FPS reali
hud-displayed = visualizzati
hud-low = 1% low
hud-compiling = Compilazione degli shader
hud-left = { $count } rimasti
hud-pipelines = Compilazione delle pipeline
hud-ready = Shader pronti
hud-loading = Caricamento
hud-recording = Registrazione dei frame
hud-saved = Registro dei frame salvato
hud-not-saved = Registro dei frame non scritto: il log dice perché
hud-unlocked = Obiettivo sbloccato
hud-found = { $count ->
    [one] { $count } obiettivo trovato nel tuo salvataggio
   *[other] { $count } obiettivi trovati nel tuo salvataggio
}

achievement-grade-platinum = Platino
achievement-grade-gold = Oro
achievement-grade-silver = Argento
achievement-grade-bronze = Bronzo
achievement-hidden = Obiettivo nascosto
achievement-hidden-about = Si vede quando lo sblocchi

f10-achievements-show = Mostra gli obiettivi nascosti
f10-achievements-show-about = Anche i nomi di quelli nascosti ancora da sbloccare, e cosa fare per averli
f10-achievements-show-ask = Raccontano parti della storia prima che tu le giochi. Premi ancora per mostrarli
f10-achievements-cover = Copri gli obiettivi nascosti
f10-achievements-cover-about = Copre di nuovo i nomi di quelli ancora da sbloccare, e cosa fare per averli
f10-achievements-count = { $unlocked } di { $all } sbloccati · { $score } di { $most } G
f10-achievements-not-kept = Gli obiettivi non vengono salvati ora: il log dice perché
f10-achievement-unlocked = Sbloccato il { $day }
f10-achievement-found = Nel salvataggio il { $day }
f10-achievement-locked = Bloccato

## The game's achievements: the names are the game's own ones, what to do is in our words

achievement-1000 = Il vizio ha un prezzo!
achievement-1000-about = Sblocca tutti gli altri
achievement-1 = Come in paradiso
achievement-1-about = Finisci la missione "Chi dorme…"
achievement-2 = Paradiso perduto
achievement-2-about = Finisci il capitolo 1 della storia
achievement-3 = T***e, culi, bei soldoni
achievement-3-about = Finisci il capitolo 2 della storia
achievement-4 = Vice City, baby!
achievement-4-about = Finisci il capitolo 3 della storia
achievement-5 = Sulla vetta del mondo, ma'
achievement-5-about = Finisci il capitolo 4 della storia
achievement-6 = Devi sapere quando scendere
achievement-6-about = Finisci l'ultima missione della storia
achievement-7 = Mi fido
achievement-7-about = Finisci la missione "Colazione on the road"
achievement-8 = Sbanca tutto
achievement-8-about = Finisci la missione "Il colpo del cartello"
achievement-9 = Questioni di famiglia
achievement-9-about = Finisci la missione "Un gioco da ragazzi"
achievement-10 = DWNFALL
achievement-10-about = Finisci la missione "Le star"
achievement-11 = Muscoli in volo
achievement-11-about = Finisci la missione "Ultima chiamata al VCIA"
achievement-12 = Coltre bianca
achievement-12-about = Finisci la missione "Operazione Savage Glory"
achievement-13 = Una lunga strada
achievement-13-about = Arriva al 100% di completamento
achievement-14 = Stunt da capogiro
achievement-14-about = Fai 250 acrobazie
achievement-15 = Tuttofare
achievement-15-about = Prova tutti e 9 i tipi di attività
achievement-16 = Cecchino
achievement-16-about = Vinci 42 medaglie d'oro ai poligoni di tiro
achievement-17 = Top Fun
achievement-17-about = Vinci una gara di droni in ognuno dei 14 luoghi
achievement-18 = Guadagna i soldi, non la gloria
achievement-18-about = Vinci 20 gare diverse
achievement-19 = Esca preparata
achievement-19-about = Batti Cal in una sfida di pesca
achievement-20 = Smanettone
achievement-20-about = Finisci uno dei videogiochi arcade
achievement-21 = Percorso di riabilitazione
achievement-21-about = Finisci l'ultima missione di Andy
achievement-22 = Ci serve una barca più grossa
achievement-22-about = Finisci l'ultima missione di Kenton
achievement-23 = Il centauro solitario
achievement-23-about = Finisci l'ultima missione di Billy
achievement-24 = Sconosciuti e folli
achievement-24-about = Finisci 8 serie di missioni di sconosciuti
achievement-25 = Domanda e offerta
achievement-25-about = Finisci l'ultima missione di Randy
achievement-26 = Centrifugami questo!
achievement-26-about = Finisci l'ultima missione di Tyrone
achievement-27 = Mentalità positiva
achievement-27-about = Medita in tutti i luoghi di meditazione
achievement-28 = Bersagli leciti
achievement-28-about = Caccia un animale unico per Bret
achievement-29 = Non toccare il mio mazzo
achievement-29-about = Completa 3 set di carte collezionabili
achievement-30 = Scansionamelo tutto!
achievement-30-about = Usa WAiNK in 100 luoghi
achievement-31 = Un'ultima cosa…
achievement-31-about = Completa 50 sfide
achievement-32 = Coppia di fuggitivi
achievement-32-about = Semina 4 stelle di sospetto insieme al partner
achievement-33 = Shopping compulsivo
achievement-33-about = Rapina 3 negozi di fila da ricercato, insieme al partner
achievement-34 = Quattro(cento) ruote
achievement-34-about = Scansiona 100 veicoli con WAiNK
achievement-35 = Pistolero
achievement-35-about = Stendi 5 nemici in una sola concentrazione in combattimento
achievement-36 = Prova a prendermi
achievement-36-about = Decolla con un aereo di linea rubato all'aeroporto
achievement-37 = Pelle coriacea
achievement-37-about = Stendi dei nemici da un carro armato rubato
achievement-38 = Mani di fata
achievement-38-about = Rapina una gioielleria senza farti notare
achievement-39 = Prelievo massimo
achievement-39-about = Rapina 5 caveau di banca e fuggi
achievement-40 = Un classico blitz
achievement-40-about = Rapina un furgone blindato e fuggi
achievement-41 = Lo Stato del divertimento
achievement-41-about = Esplora tutta la Leonida
achievement-42 = Disinfestazione
achievement-42-about = Rapina un covo di ognuna delle 9 bande
achievement-43 = In principio…
achievement-43-about = Bevi un cocktail a Ocean Beach
achievement-44 = Corsia preferenziale
achievement-44-about = Esci dalla vetrina di un autosalone con la Banshee blu
achievement-45 = Giochiamo a bowling
achievement-45-about = Rapina il Kingpin Bowling e fuggi
achievement-46 = Record personale
achievement-46-about = Porta al massimo la forza di Jason e di Lucia
achievement-47 = Contano i fatti
achievement-47-about = Fai 500 azioni che cambiano il profilo criminale
achievement-48 = Sfortuna, forse
achievement-48-about = Rifai la rapina del prologo con la sola Lucia e fuggi a piedi
achievement-49 = La verità è là fuori
achievement-49-about = Scopri che cosa appare di notte in campagna
achievement-50 = Strike!
achievement-50-about = Prendi a calci 10 passanti da una moto in 60 secondi
achievement-51 = Un centesimo dopo l'altro
achievement-51-about = Ricicla 250.000 $
achievement-52 = Trattati bene
achievement-52-about = Spendi 100.000 $ nei negozi
achievement-53 = Posto riservato
achievement-53-about = Possiedi tutti gli 8 garage
achievement-54 = Ci metto un secondo
achievement-54-about = Registra 10 veicoli con Scooter Bros.

## The launcher: the converted game files packed again

launcher-repack-title = Miglioramento dei file di gioco
launcher-repack-intro = I file di gioco convertiti passano a una forma più recente, che può ridurre gli scatti nel gioco.
launcher-repack-work = Conversione nella forma più recente
launcher-repack-checking = Controllo dei file: l'ultima volta è stato interrotto
launcher-repack-reclaiming = Liberazione dello spazio su disco
launcher-repack-getting-ready = Preparazione
launcher-repack-done = { $done } di { $total } GB
launcher-repack-time-left = Ancora { $minutes } min circa
launcher-repack-time-soon = Calcolo del tempo rimasto
launcher-why-button = Perché ci vuole tanto?
launcher-why-title = Perché ci vuole tanto
launcher-repack-why-work = Le texture e i dati del mondo, già convertiti, vengono compressi di nuovo in una forma che il processore apre più in fretta mentre giochi. Tutto, fino a circa 257 GB, viene aperto, ricompresso e controllato pezzo per pezzo.
launcher-repack-why-once = Succede una volta sola. Puoi fermare, giocare e continuare dopo. Altri programmi lo rallentano; se qui sopra gli dai più processore, è più veloce.
launcher-repack-keeps = Puoi fermare in qualsiasi momento. Ciò che è fatto resta, e puoi giocare prima che il resto sia pronto.
launcher-repack-offer = I file di gioco convertiti possono passare a una forma più recente, che può ridurre gli scatti nel gioco. Servono circa { $minutes } min.
launcher-repack-button = Migliora i file
launcher-repack-confirm = Servono circa { $needed } GB liberi, e i file crescono di circa { $grows } GB. Puoi fermare in qualsiasi momento e giocare prima che sia finito.
launcher-repack-start = Avvia
launcher-repack-short = I file di gioco convertiti possono passare a una forma più recente, ma servono circa { $needed } GB liberi. Il loro disco ne ha { $free }.
launcher-repack-finished = I file di gioco sono nella forma più recente.
launcher-repack-stopped = Ciò che è fatto resta, e puoi giocare. Il pulsante qui sotto continua con il resto.

## The launcher: why "Low video memory" is on or off

launcher-low-memory-on = Accesa: questa GPU ha { $size } GB.
launcher-low-memory-off = Spenta: questa GPU ha { $size } GB.
launcher-low-memory-large = Questa GPU ha { $size } GB. Con più di 8 GB al primo avvio è spenta.
launcher-low-memory-small = Questa GPU ha { $size } GB. Con 8 GB o meno al primo avvio è accesa, tranne quando la grafica è integrata nel processore.
launcher-low-memory-open = Il prossimo avvio del gioco la accende se la GPU ha 8 GB o meno. Questa GPU ha { $size } GB.
launcher-low-memory-unknown = Non è stato possibile leggere la memoria della GPU.
