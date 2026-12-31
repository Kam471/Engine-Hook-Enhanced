### EngineHook: Deutsch (de). The source of every text is en.ftl; docs/translating.md says how
### this file is written, checked and tried. Not checked by a native speaker yet.

## Words used in many places

common-on = Ein
common-off = Aus
common-default = Standard
common-custom = Eigene

## The interface language (this setting)

f10-interface-language = Menüsprache
f10-interface-language-about = Sprache dieses Menüs

## F10: head, pages and the keys at the bottom

f10-tab-graphics = Grafik
f10-tab-advanced = Erweitert
f10-tab-display = Anzeige
f10-tab-overlay = Overlay
f10-tab-game = Spiel
f10-tab-achievements = Erfolge
f10-close = Schließen
f10-warning = Experimentell: Diese Einstellungen können das Spiel abstürzen lassen, das Bild stören oder es verlangsamen. Immer nur eine ändern.
f10-experimental = Achtung: getestet ist nur das Profil { $preset }. Anderes kann Fehler machen
f10-experimental-now =
    { $count ->
        [0] Jetzt: wie getestet
        [one] Jetzt: { $count } abweichend
       *[other] Jetzt: { $count } abweichend
    }
f10-tried-tested = Getestet
f10-tried-experimental = Experimentell
f10-tried-as = Wie { $preset }
f10-note-game = Diese haben Vorrang vor dem, was ein Spielstand sich merkt

f10-key-up-down = Auf Ab
f10-key-left-right = Links Rechts
f10-key-enter = Eingabe
f10-key-del = Entf
f10-key-tab = Tab
f10-key-shift-up-down = Umschalt + Auf Ab
f10-key-esc = Esc
f10-does-choose = wählen
f10-does-change = ändern
f10-does-default = Standard
f10-does-next-page = nächste Seite
f10-does-next-group = nächste Gruppe
f10-does-close = schließen
f10-pad-dpad = Steuerkreuz
f10-pad-a = A, Kreuz
f10-pad-x = X, Quadrat
f10-pad-shoulders = LB RB, L1 R1
f10-pad-triggers = LT RT, L2 R2
f10-pad-b = B, Kreis
f10-does-choose-change = wählen, ändern
f10-does-press = drücken
f10-does-page = Seite
f10-does-group = Gruppe
f10-saved-on-closing = Beim Schließen gespeichert

## F10: what a row shows

f10-mark-now = Sofort
f10-mark-pause = Kurze Pause
f10-mark-next-start = Nächster Start
f10-mark-not-used = Noch ungenutzt
f10-mark-locked = Gesperrt
f10-mark-no-effect = Keine Wirkung
f10-mark-not-available = Nicht verfügbar
f10-mark-part-pause = Teils nach kurzer Pause
f10-mark-part-next-start = Teils beim nächsten Start
f10-reset = Zurück
f10-show = Zeigen
f10-hide = Verbergen
f10-default-is = Standard: { $value }
f10-now-is = Jetzt: { $value }
f10-go-to = Gehe zu { $setting }
f10-risk-is = Risiko: { $risk }
f10-in-game-code = Im Code des Spiels: { $section }
f10-section-video = Video
f10-section-graphics = Grafik
f10-section-advanced-graphics = Erweiterte Grafik
f10-value-another = ein anderer Wert
f10-value-not-read = noch nicht gelesen
f10-value-with-note = { $value } ({ $note })
f10-note-default = Standard
f10-note-beyond = darüber hinaus
f10-note-none = keine

f10-applies-now = Gilt sofort
f10-applies-part-pause = Gilt sofort, ein Teil nach einer kurzen Pause
f10-applies-part-next-start = Gilt sofort, ein Teil beim nächsten Start des Spiels
f10-applies-pause = Gilt nach einer kurzen Pause: Das Spiel richtet seine Grafik neu ein
f10-applies-next-start = Gilt beim nächsten Start des Spiels
f10-applies-not-used = Gespeichert, aber von dieser Version noch nicht genutzt

f10-only-with-fsr4 = Nur mit dem Upscaler FSR 4
f10-only-with-taa = Nur mit Temporalem AA und ohne Upscaler
f10-only-with-first-person = Nur mit eingeschalteter Ego-Perspektive
f10-no-shading-rate = Diese Grafikkarte hat kein Variable Rate Shading
f10-no-fsr4 = FSR 4 ist auf dieser Karte nicht verfügbar
f10-own-refused = Dein eigener Upscaler ist nicht gestartet, siehe Log

## F10: buttons that are no setting

f10-give-back = Alle Grafikeinstellungen zurücksetzen
f10-give-back-about = Jede Grafikeinstellung zurück auf ihren Standard, auch die erweiterten
f10-reset-advanced = Erweiterte Einstellungen zurücksetzen
f10-reset-advanced-about = Die Einstellungen dieser Seite zurück auf ihre Standards
f10-unsupported = Ohne Wirkung oder unklar
f10-unsupported-about = Was das Spiel nicht liest, was unklar ist und was eine andere Zeile bestimmt
f10-unsupported-count = Ohne Wirkung oder unklar ({ $count })
f10-unsupported-short = Ohne Wirkung
f10-window-mode = Fenstermodus
f10-window-mode-about = Ein Fenster oder randlos über den ganzen Bildschirm, bis du beendest
f10-to-full-screen = Zum Vollbild wechseln
f10-to-window = Zum Fenster wechseln
f10-press-again = Zum Ausführen noch einmal drücken
f10-profile-note = Auflösung und Bildratenlimit bleiben, wie sie sind
f10-preset-note = Experimentell: die wichtigsten Stufen beider Seiten

## F10: the line at the bottom when something went wrong

f10-status-file-unused = { $file }: { $error } (Standardwerte in Gebrauch)
f10-status-line-unused = { $file }: { $error } (Zeile nicht genutzt)
f10-status-not-saved = nicht gespeichert: { $error }
f10-status-not-applied = Nicht angewendet: { $why } ({ $name })
f10-status-graphics-refused = Grafikeinstellungen nicht angewendet: { $name }
f10-status-hdr-changed = HDR des Bildschirms wurde umgestellt: Das Spiel folgt beim nächsten Start
f10-scaling = Gerendert { $render } -> Ausgabe { $output } ({ $how })
f10-scaling-native = nativ
f10-scaling-by = { $name }, { $percent } %
f10-scaling-by-active = { $name }, { $percent } %; aktiv { $active }
f10-scaling-own = dein eigener Upscaler

## F10: the headings of the graphics settings

f10-group-audio = Audio
f10-group-distances = Entfernung und Texturen
f10-group-light = Licht und Schatten
f10-group-water = Wasser und Spiegelungen
f10-group-people = Personen und Kamera
f10-group-behaviour = KI und Physik
f10-group-system = Grafikkarte und Bild
f10-group-screen-effects = Bildschirmeffekte

## F10: the port's own settings

f10-fps-cap = Bildratenlimit
f10-fps-cap-about = Höchste Bilder pro Sekunde; Auto folgt dem Monitor
f10-fps-uncapped = Unbegrenzt
f10-present = Bildausgabe
f10-present-about = Ohne V-Sync: kleinste Verzögerung; Tearing auf Monitoren ohne VRR
f10-present-without-vsync = Ohne V-Sync (VRR)
f10-present-vsync = V-Sync
f10-output = Ausgabeauflösung
f10-output-about = Größe des Bildes, das du siehst; 5120 x 2880 braucht einen Upscaler
f10-upscaler = Upscaler
f10-upscaler-native = Aus (nativ)
f10-upscaler-native-about = Kein Upscaling, bis 3840 x 2160: gerendert wird in der Ausgabeauflösung
f10-upscaler-rockstar = Rockstar (der des Spiels)
f10-upscaler-rockstar-about = Der TAA-Upscaler des Spiels: Szene mit 2/3, TAA bis zur Ausgabe
f10-upscaler-fsr4-about = AMD FSR 4 anstelle des TAA des Spiels, mit der Render-Skalierung
f10-upscaler-own = Dein eigener Upscaler
f10-upscaler-own-about = Der Upscaler, den du installiert hast, anstelle des TAA des Spiels
f10-upscaler-own-model = Dein eigener Upscaler wählt sein Modell selbst: auf Auto lassen
f10-render-scale = Render-Skalierung
f10-render-scale-about = Anteil der Ausgabeauflösung, den FSR 4 rendert; niedriger ist schneller
f10-scale-native = 100 % (nativ)
f10-scale-game = 67 % (die des Spiels)
f10-scale-100 = 100 %
f10-scale-77 = 77 % (Ultra-Qualität)
f10-scale-67 = 67 % (Qualität)
f10-scale-59 = 59 % (Ausgewogen)
f10-scale-50 = 50 % (Leistung)
f10-fsr4-model = FSR-4-Modell
f10-fsr4-model-about = Auto lässt AMD das Modell wählen, das zur Grafikkarte passt
f10-auto = Auto
f10-auto-amd = Auto (AMD)
f10-language = Sprache
f10-language-about = Sprache der Texte und Menüs des Spiels
f10-language-auto = Auto (Windows)
f10-subtitles = Untertitel
f10-subtitles-about = Was die Figuren sagen, als Text
f10-anti-lag-about = Nur AMD: weniger Eingabeverzögerung, wenn die Grafikkarte die Grenze ist
f10-first-person = Ego-Perspektive
f10-first-person-about = Ein: Eine Taste schaltet sie um, B, wenn du keine andere gewählt hast
f10-speed-limiter = R2-Tempohalter (DualSense)
f10-speed-limiter-about = R2 am Druckpunkt: Tempo der Straße. Durchdrücken: Vollgas
f10-first-person-fov = Sichtfeld in der Ego-Perspektive
f10-first-person-fov-about = Wie weit du zu Fuß zur Seite siehst; Zielfernrohre bleiben gleich
f10-third-person-fov = Sichtfeld von hinten
f10-third-person-fov-about = Wie weit du zu Fuß und im Auto zur Seite siehst; Zielen zoomt weiter
f10-fov-game = Das des Spiels
f10-fov-degrees = { $degrees } Grad
f10-perf-overlay = Leistungs-Overlay
f10-perf-overlay-about = Kompakt zeigt auch Framezeit und 1 % Low; Voll auch Last und Speicher
f10-perf-fps = Nur FPS
f10-perf-compact = Kompakt
f10-perf-full = Voll
f10-text-size = Textgröße
f10-text-size-about = Größe des Textes im Menü
f10-size-small = Klein
f10-size-medium = Mittel
f10-size-large = Groß
f10-counter-corner = Position des Zählers
f10-counter-corner-about = Die Bildschirmecke für den Zähler und seine Hinweise
f10-corner-top-left = Oben links
f10-corner-top-right = Oben rechts
f10-corner-bottom-left = Unten links
f10-corner-bottom-right = Unten rechts
f10-counter-size = Größe des Zählers
f10-counter-size-about = Größe des Zählers und seiner Hinweise; folgt der Bildschirmhöhe
f10-preset = Alle Qualitätsstufen
f10-preset-about = Experimentell: die wichtigsten Stufen beider Seiten
f10-profile = Konsolenprofil
f10-profile-about = Grafik wie auf dieser Konsole; Auflösung und Bildratenlimit bleiben
f10-low-memory = Wenig Videospeicher
f10-low-memory-about = Für 8-GB-Karten: gröbere Lampenschatten und Spiegel sparen VRAM
f10-texture-detail = Texturdetail
f10-texture-detail-about = Wie früh Texturen mit der Entfernung weicher werden
f10-grass-distance = Grasdistanz
f10-grass-distance-about = Wo das Gras endet
f10-world-distances = Boden und Umgebung
f10-world-distances-about = Wo Boden und Umgebung zu einfacheren Modellen werden

f10-effect-depth-of-field = Tiefenschärfe
f10-effect-depth-of-field-about = Unschärfe dessen, was nicht im Fokus ist, auch in Zwischensequenzen
f10-effect-vignette = Vignette
f10-effect-vignette-about = Dunklere Ecken, die ganze Zeit
f10-effect-dark-edges = Dunkle Bildschirmränder
f10-effect-dark-edges-about = Ein dunkler Verlauf entlang der Ränder, zusätzlich zur Vignette
f10-effect-heat-haze = Hitzeflimmern
f10-effect-heat-haze-about = Luft, die über Hitze flimmert; Nebel und Licht bleiben
f10-effect-aim-vignette = Vignette beim Zielen
f10-effect-aim-vignette-about = Dunklere Ecken beim Zielen oder bei schneller Bewegung

## F10: values of the game's graphics settings

f10-level-low = Niedrig
f10-level-medium = Mittel
f10-level-high = Hoch
f10-level-ultra = Ultra
f10-value-reduced = Reduziert
f10-value-full = Voll
f10-value-half = Halb
f10-value-between = Dazwischen
f10-value-quarter = Viertel
f10-value-eighth = Achtel
f10-value-normal = Normal
f10-value-double = Doppelt

## F10: why a row of the game's settings is not an ordinary one

f10-state-unread = Keine Wirkung gefunden: Nichts im Spiel liest es
f10-state-reset-only = Keine Wirkung gefunden: Eine Änderung löst nur einen Frame-Reset aus
f10-state-unseen = Keine sichtbare Wirkung bekannt
f10-risk-may-crash = Kann das Spiel abstürzen lassen
f10-risk-beyond = Die Werte „darüber hinaus“ liegen außerhalb des Menübereichs des Spiels
f10-state-set-by-output = Bestimmt durch Ausgabeauflösung
f10-state-port-chooses = Der Port wählt es mit seinen eigenen Anzeigeeinstellungen

f10-cost-gpu = Höher kostet mehr GPU-Zeit
f10-cost-memory = Höher braucht mehr Videospeicher
f10-cost-both = Höher kostet GPU-Zeit und Videospeicher
f10-cost-processor = Niedriger gibt dem Prozessor weniger zu tun
f10-cost-on-gpu = An kostet GPU-Zeit
f10-cost-on-both = An kostet GPU-Zeit und Videospeicher
f10-cost-on-processor = An gibt dem Prozessor weniger zu tun
f10-cost-fewer = Höher zeichnet weniger und spart GPU-Zeit
f10-cost-lower-gpu = Niedriger kostet mehr GPU-Zeit
f10-cost-full-memory = Voll braucht mehr Videospeicher
f10-cost-full-gpu = Voll kostet die meiste GPU-Zeit
f10-cost-darker = Höher macht sie dunkler
f10-cost-blur = Höher macht unschärfer
f10-cost-draw-distance = Niedriger ist schneller und spart bis etwa 390 MB Videospeicher
f10-cost-sun = Ultra kostet die meiste GPU-Zeit; Mittel die wenigste, nicht Niedrig
f10-cost-strength = 0 schaltet sie ab; die anderen kosten gleich viel GPU-Zeit
f10-cost-upgrades = Höher: früher scharf, aber ein Bild kann länger dauern
f10-cost-rt-structure = Niedrig spart etwa 120 MB, war in unserem Versuch aber langsamer
f10-cost-shading = An spart 0,1 bis 0,6 ms je Bild
f10-cost-triple = An braucht bei 4K 63 MB mehr; wir sahen keinen Gewinn
f10-cost-grass = Näher spart GPU-Zeit: 0,1 bis 0,2 ms mit der nächsten Zeile
f10-cost-nearer = Näher spart GPU-Zeit
f10-cost-texture-detail = 50 % spart etwa 245 MB Videospeicher

## Names of techniques (LOD, BVH, RT, TAA, MSAA, FSR) stay as they are.

f10-knob-ambient-lighting = Umgebungslicht
f10-knob-ambient-lighting-about = Weicher Schatten in Ecken und wo sich Dinge berühren

f10-knob-sun-cascades = Sonnenschatten
f10-knob-sun-cascades-about = Wie scharf die Schatten der Sonne sind

f10-knob-global-illumination = Globale Beleuchtung
f10-knob-global-illumination-about = Licht, das von Dingen zurückgeworfen wird, und Spiegelungen

f10-knob-hair = Haare
f10-knob-hair-about = Haarsträhnen; sichtbar bei viel Haar aus der Nähe

f10-knob-lighting = Beleuchtung
f10-knob-lighting-about = Niedrig schaltet Teile des Lichts ab

f10-knob-local-light-maps = Schatten lokaler Lichter
f10-knob-local-light-maps-about = Wie scharf die Schatten von Lampen sind

f10-knob-planar-reflections = Spiegel
f10-knob-planar-reflections-about = Qualität der Spiegel; nur mit einem Spiegel im Bild sichtbar

f10-knob-particles = Partikel
f10-knob-particles-about = Rauch, Funken und Feuer

f10-knob-reflections = Spiegelungen
f10-knob-reflections-about = Reflexionskarten: Niedrig 128 px, Hoch 256 px

f10-knob-taa = Temporales AA
f10-knob-taa-about = Glättet Kanten über mehrere Bilder; Aus lässt sie gezackt

f10-knob-tessellation = Tessellation
f10-knob-tessellation-about = Relief von unebenem Boden und Wänden; aus der Nähe sichtbar

f10-knob-decals = Decals
f10-knob-decals-about = Wie weit entfernt neue Spuren erscheinen, etwa Einschusslöcher

f10-knob-particle-lighting = Partikelbeleuchtung
f10-knob-particle-lighting-about = Wie Rauch, Funken und Staub das Licht annehmen

f10-knob-scattering-volume = Streuvolumen
f10-knob-scattering-volume-about = Lichtstreuung in der Luft

f10-knob-terrain = Gelände
f10-knob-terrain-about = Schärfe des Bodens; sichtbar bei schneller Bewegung

f10-knob-terrain-sun-maps = Geländeschatten
f10-knob-terrain-sun-maps-about = Schatten, die das Gelände wirft

f10-knob-trees = Bäume
f10-knob-trees-about = Bäume im Wind und in Spiegelungen; in Bewegung sichtbar

f10-knob-imposters = Imposter
f10-knob-imposters-about = Schärfe der flachen Bilder, die für ferne Dinge stehen

f10-knob-volumetrics-lighting = Volumetrische Beleuchtung
f10-knob-volumetrics-lighting-about = Wie fein Licht durch Nebel fällt

f10-knob-volumetrics-raymarch = Volumetrisches Raymarching
f10-knob-volumetrics-raymarch-about = Wie glatt Nebel und Lichtstrahlen aussehen

f10-knob-water-lighting = Wasserbeleuchtung
f10-knob-water-lighting-about = Wie Wasser beleuchtet wird

f10-knob-water-reflections = Wasserspiegelungen
f10-knob-water-reflections-about = Spiegelungen auf dem Wasser

f10-knob-water-refraction = Wasserbrechung
f10-knob-water-refraction-about = Was durch das Wasser zu sehen ist

f10-knob-water-simulation = Wassersimulation
f10-knob-water-simulation-about = Wie fein sich Wasser bewegt: Wellen und Kräusel

f10-knob-water-tessellation = Wasser-Tessellation
f10-knob-water-tessellation-about = Wie fein die Wasseroberfläche geformt ist
f10-knob-water-tessellation-risk = Ultra liegt außerhalb des Menübereichs des Spiels

f10-knob-rt-structure = RT-Struktur (BVH)
f10-knob-rt-structure-about = Wie fein das Raytracing die Welt sieht

f10-knob-rt-sun = RT-Qualität der Sonne
f10-knob-rt-sun-about = Über Niedrig: Raytracing für die Schatten der Sonne

f10-knob-alpha-transmission = Licht durch Laub
f10-knob-alpha-transmission-about = Licht durch Laub; Niedrig lässt es bei kleinen Dingen weg

f10-knob-hair-simulation = Haarsimulation
f10-knob-hair-simulation-about = Bewegung der Haare; nur sichtbar, wenn sie sich bewegen

f10-knob-texture-streaming = Textur-Streaming
f10-knob-texture-streaming-about = Wie viel Speicher das Spiel für Texturen behält

f10-knob-grass-sun-occlusion = Grasschatten
f10-knob-grass-sun-occlusion-about = Schatten von Gras; Niedrig hat keine

f10-knob-draw-distance = Sichtweite (LOD)
f10-knob-draw-distance-about = Bis wohin Dinge ihre vollen Modelle behalten

f10-knob-texture-distance = Texturdistanz
f10-knob-texture-distance-about = Bis wohin Texturen scharf bleiben

f10-knob-small-cull = Kleine Objekte auslassen
f10-knob-small-cull-about = Kleinere Dinge werden nicht gezeichnet; 0 zeichnet alles

f10-knob-texture-upgrades = Textur-Upgrades/Frame
f10-knob-texture-upgrades-about = Nur das Tempo: Texturen, die pro Frame schärfer werden

f10-knob-vehicle-detail-bias = Detail-Bias der Fahrzeuge
f10-knob-vehicle-detail-bias-about = Wie früh Fahrzeuge zu einfacheren Modellen werden

f10-knob-screen-space-sun = Screen-Space-Sonnenverd.
f10-knob-screen-space-sun-about = Kontaktschatten auf Personen in der Sonne, 0 bis 1

f10-knob-height-map-sun = Height-Map-Sonnenverd.
f10-knob-height-map-sun-about = Schatten auf fernem Land; bei tiefer Sonne sichtbar, 0 bis 1

f10-knob-tinted-alpha-occlusion = Verd. getönter Scheiben
f10-knob-tinted-alpha-occlusion-about = Farbige Sonnenschatten durch getöntes Glas

f10-knob-particle-occlusion = Sonnenverdeckung der Partikel
f10-knob-particle-occlusion-about = Rauch und Staub werfen Schatten in der Sonne

f10-knob-variable-rate-shading = Variable Rate Shading
f10-knob-variable-rate-shading-about = Gras und manche anderen Dinge werden gröber gezeichnet
f10-knob-variable-rate-shading-risk = Gras wird körniger

f10-knob-skin-scattering = Licht in der Haut
f10-knob-skin-scattering-about = Weiches Licht unter der Haut; aus der Nähe zu sehen

f10-knob-damage-models = Schadensmodelle
f10-knob-damage-models-about = Modelle beschädigter Dinge; nur an Schäden sichtbar

f10-knob-decoration-size = Größe des Dekorationsziels
f10-knob-decoration-size-about = Schärfe von Tattoos und Blut auf Personen; aus der Nähe sichtbar

f10-knob-deep-surface = Tiefe Oberflächen
f10-knob-deep-surface-about = Boden, der nachgibt, etwa Sand und Schlamm

f10-knob-hair-memory = Haarspeicher
f10-knob-hair-memory-about = Videospeicher für Haare: etwa 47 bis 126 MB

f10-knob-motion-blur = Bewegungsunschärfe
f10-knob-motion-blur-about = Unschärfe schneller Bewegung; keine, wenn alles stillsteht

f10-knob-motion-blur-limit = Limit der Bewegungsunschärfe
f10-knob-motion-blur-limit-about = Die längste Unschärfe; braucht Bewegungsunschärfe und Bewegung

f10-knob-motion-blur-strength = Stärke der Bewegungsunschärfe
f10-knob-motion-blur-strength-about = Stärke der Unschärfe; braucht Bewegungsunschärfe und Bewegung

f10-knob-surface-relief = Oberflächenrelief
f10-knob-surface-relief-about = In flache Oberflächen gezeichnetes Relief (Parallaxe)

f10-knob-rt-local = RT-Lampenschatten
f10-knob-rt-local-about = Über Niedrig: Raytracing für die Schatten der Lampen

f10-knob-rt-far-lights = RT-Schatten ferner Lichter
f10-knob-rt-far-lights-about = Raytracing-Schatten ferner Lampen; RT Sonne über Niedrig

f10-knob-see-through-shadows = Größe durchsichtiger Schatten
f10-knob-see-through-shadows-about = Schärfe der Schatten von Glas und Stoff

f10-knob-soft-shadows = Weiche Schatten
f10-knob-soft-shadows-about = Wie weich die Ränder der Sonnenschatten sind

f10-knob-sharpening = Schärfen
f10-knob-sharpening-about = Das des Spiels; wirkt nur mit Temporalem AA und ohne Upscaler

f10-knob-reflection-samples = Reflexions-Samples
f10-knob-reflection-samples-about = Samples der Screen-Space-Reflexionen

f10-knob-vehicle-textures = Fahrzeugtexturen
f10-knob-vehicle-textures-about = Größte Texturgröße der Fahrzeuge

f10-knob-hd-vehicles = Fahrzeuge in vollem Detail
f10-knob-hd-vehicles-about = Fahrzeuge in deiner Nähe in vollem Detail

f10-knob-fog-full-size = Nebelgröße ohne Limit
f10-knob-fog-full-size-about = Nebel in 1/2 der Bildgröße; Aus: 3/8

f10-knob-water-reflection-width = Breite der Wasserspiegelung
f10-knob-water-reflection-width-about = Breite des Ziels der Wasserspiegelung, in Pixeln

f10-knob-water-reflection-height = Höhe der Wasserspiegelung
f10-knob-water-reflection-height-about = Höhe des Ziels der Wasserspiegelung, in Pixeln

f10-knob-water-screen-reflections = Screen-Space-Wasserspiegelung
f10-knob-water-screen-reflections-about = Screen-Space-Reflexionen auf dem Wasser

f10-knob-water-waves = Wellen der Wasseroberfläche
f10-knob-water-waves-about = Wie fein die Wellen auf dem Wasser sind

f10-knob-weapon-textures = Waffentexturen
f10-knob-weapon-textures-about = Größte Texturgröße der Waffen

f10-knob-time-cycle = Qualität der Tageszeit
f10-knob-time-cycle-about = Eine Stufe von Licht und Wetter über den Tag

f10-knob-mip-bias = Schärfe-Bias der Texturen
f10-knob-mip-bias-about = Unter 0 sind Texturen schärfer und flimmern mehr

f10-knob-texture-distance-near = Texturdist., feine Mat.
f10-knob-texture-distance-near-about = Texturdistanz der als hoch markierten Materialien

f10-knob-texture-distance-medium = Texturdist., mittlere Mat.
f10-knob-texture-distance-medium-about = Texturdistanz der als mittel markierten Materialien

f10-knob-texture-distance-low = Texturdist., einfache Mat.
f10-knob-texture-distance-low-about = Texturdistanz der als niedrig markierten Materialien

f10-knob-texture-distance-buildings = Texturdist., Gebäude
f10-knob-texture-distance-buildings-about = Texturdistanz der Gebäude

f10-knob-texture-distance-objects = Texturdist., Objekte
f10-knob-texture-distance-objects-about = Texturdistanz der Objekte

f10-knob-texture-distance-hd = Texturdist., HD-Modelle
f10-knob-texture-distance-hd-about = Texturdistanz der Modelle in vollem Detail

f10-knob-texture-distance-orphan-hd = Texturdist., einzelne HD
f10-knob-texture-distance-orphan-hd-about = Texturdistanz der HD-Modelle ohne ferne Modelle

f10-knob-texture-distance-lod = Texturdist., ferne Modelle
f10-knob-texture-distance-lod-about = Texturdistanz der fernen (LOD-)Modelle

f10-knob-texture-distance-slod1 = Texturdist., fern 1
f10-knob-texture-distance-slod1-about = Texturdistanz der ferneren Modelle, Stufe 1

f10-knob-texture-distance-slod2 = Texturdist., fern 2
f10-knob-texture-distance-slod2-about = Texturdistanz der ferneren Modelle, Stufe 2

f10-knob-texture-distance-slod3 = Texturdist., fern 3
f10-knob-texture-distance-slod3-about = Texturdistanz der ferneren Modelle, Stufe 3

f10-knob-texture-distance-slod4 = Texturdist., fern 4
f10-knob-texture-distance-slod4-about = Texturdistanz der ferneren Modelle, Stufe 4

f10-knob-lens-flare-size = Größe der Lens Flares
f10-knob-lens-flare-size-about = Größe, in der die Lens Flares gezeichnet werden

f10-knob-triple-buffering = Dreifachpufferung
f10-knob-triple-buffering-about = Das Spiel nutzt 3 Bilder im Wechsel statt 2

f10-knob-fullscreen-size = Vollbildauflösung
f10-knob-fullscreen-size-about = Größe des Bildes

f10-knob-frame-rate-limit = Bildratenbegrenzung
f10-knob-frame-rate-limit-about = Höchste Bilder pro Sekunde
f10-knob-frame-rate-limit-state = Bestimmt durch Bildratenlimit

f10-knob-vertical-sync = V-Sync
f10-knob-vertical-sync-about = Warten auf den Bildschirm
f10-knob-vertical-sync-state = Bestimmt durch Bildausgabe

f10-knob-ui-overlay = Eigenes Bild der Oberfläche
f10-knob-ui-overlay-about = Die Oberfläche in ihrer eigenen Größe gezeichnet

f10-knob-ui-size = Auflösung der Oberfläche
f10-knob-ui-size-about = Größe, in der die Oberfläche gezeichnet wird

f10-knob-windowed = Fenstermodus
f10-knob-windowed-about = Fenster oder Vollbild
f10-knob-windowed-state = Immer ein Fenster, in der Größe der Ausgabeauflösung

f10-knob-windowed-size = Fensterauflösung
f10-knob-windowed-size-about = Größe des Fensters

f10-knob-ai-behaviour = KI-Verhalten
f10-knob-ai-behaviour-about = Verhalten der Figuren

f10-knob-ai-components = KI-Komponenten
f10-knob-ai-components-about = Teile des Denkens der Figuren

f10-knob-ai-motion = KI-Bewegung
f10-knob-ai-motion-about = Wie nah Personen sein müssen, um sich voll detailliert zu bewegen

f10-knob-ai-time-slices = KI-Aktualisierungsrate
f10-knob-ai-time-slices-about = Wie oft neue Personen denken: 10 bis 25 Mal je Sekunde

f10-knob-audio-voices = Stimmenbudget
f10-knob-audio-voices-about = Wie viele Klänge zugleich zu hören sind

f10-knob-audio-ambisonics = Budget der Surround-Umgebung
f10-knob-audio-ambisonics-about = Wie viel Umgebungsklang zugleich zu hören ist

f10-knob-audio-groups = Gruppen von Klangumgebungen
f10-knob-audio-groups-about = Wie viele Klänge den Hall ihres eigenen Ortes haben

f10-knob-audio-metrics = Detail der Klangumgebung
f10-knob-audio-metrics-about = Wie fein der Hall eines Ortes berechnet wird

f10-knob-audio-slow-updates = Weniger Klang-Updates
f10-knob-audio-slow-updates-about = Klänge folgen ihrer Quelle seltener

f10-knob-physics = Physik
f10-knob-physics-about = Niedrig und Mittel rechnen einfacher; das Bild ändert sich nicht
f10-knob-physics-risk = Unter Hoch können sich Dinge anders bewegen

f10-knob-anisotropic-filtering = Anisotrope Filterung
f10-knob-anisotropic-filtering-about = Schärfe von Straßen und Wänden aus schrägem Blick

f10-knob-fsr-sharpening = FSR-4-Schärfen
f10-knob-fsr-sharpening-about = Schärfen, das FSR 4 seinem Bild gibt; 1 ist am stärksten

f10-knob-fur = Fell
f10-knob-fur-about = Wie dicht Fell aussieht

f10-knob-people-textures = Personentexturen
f10-knob-people-textures-about = Größte Texturgröße der Personen

f10-knob-people-prop-textures = Texturen der Sachen von Personen
f10-knob-people-prop-textures-about = Schärfe dessen, was Personen tragen

f10-knob-rt-moving-things = Bewegte RT-Schatten
f10-knob-rt-moving-things-about = Bewegte Dinge in RT-Lampenschatten, nachts; RT bleibt an

f10-knob-long-shadows = Lange Schatten
f10-knob-long-shadows-about = Schatten, die weiter reichen

f10-knob-sharpening-strength = Stärke des Schärfens
f10-knob-sharpening-strength-about = Wie stark das Schärfen des Spiels ist, 0 bis 1

f10-knob-map-smoothing = Kantenglättung der Karte
f10-knob-map-smoothing-about = Kantenglättung (MSAA) der Karte

f10-knob-graphics-card = Grafikkarte
f10-knob-graphics-card-about = Die Karte, mit der das Spiel zeichnet

f10-knob-monitor = Monitor
f10-knob-monitor-about = Der Monitor, auf dem das Spiel angezeigt wird

hud-real = echte FPS
hud-displayed = angezeigt
hud-low = 1 % Low
hud-compiling = Shader werden kompiliert
hud-left = noch { $count }
hud-pipelines = Pipelines werden kompiliert
hud-ready = Shader bereit
hud-loading = Lädt
hud-recording = Frames werden aufgezeichnet
hud-saved = Frame-Protokoll gespeichert
hud-not-saved = Frame-Protokoll nicht geschrieben: das Protokoll nennt den Grund
hud-unlocked = Erfolg freigeschaltet
hud-found = { $count ->
    [one] { $count } Erfolg in deinem Spielstand gefunden
   *[other] { $count } Erfolge in deinem Spielstand gefunden
}

achievement-grade-platinum = Platin
achievement-grade-gold = Gold
achievement-grade-silver = Silber
achievement-grade-bronze = Bronze
achievement-hidden = Verborgener Erfolg
achievement-hidden-about = Sichtbar, sobald er freigeschaltet ist

f10-achievements-show = Verborgene Erfolge zeigen
f10-achievements-show-about = Auch die Namen der verborgenen, die noch fehlen, und was dafür zu tun ist
f10-achievements-show-ask = Sie verraten Teile der Geschichte, bevor du sie spielst. Zum Zeigen noch einmal drücken
f10-achievements-cover = Verborgene Erfolge verdecken
f10-achievements-cover-about = Verdeckt wieder die Namen der Erfolge, die noch fehlen, und was dafür zu tun ist
f10-achievements-count = { $unlocked } von { $all } freigeschaltet · { $score } von { $most } G
f10-achievements-not-kept = Erfolge werden gerade nicht gespeichert: das Log sagt, warum
f10-achievement-unlocked = Freigeschaltet am { $day }
f10-achievement-found = Im Spielstand am { $day }
f10-achievement-locked = Gesperrt

## The game's achievements: the names are the game's own ones, what to do is in our words

achievement-1000 = Vice Got a Price!
achievement-1000-about = Schalte alle anderen frei
achievement-1 = Just Like Paradise
achievement-1-about = Schließe die Mission „Angeltour“ ab
achievement-2 = Paradise Lost
achievement-2-about = Schließe Kapitel 1 der Geschichte ab
achievement-3 = T****n, Ärsche & Drogengeld
achievement-3-about = Schließe Kapitel 2 der Geschichte ab
achievement-4 = Vice City, Baby!
achievement-4-about = Schließe Kapitel 3 der Geschichte ab
achievement-5 = Die Welt gehört uns, Ma
achievement-5-about = Schließe Kapitel 4 der Geschichte ab
achievement-6 = Du musst wissen, wann du abspringen musst
achievement-6-about = Schließe die letzte Mission der Geschichte ab
achievement-7 = Volles Vertrauen
achievement-7-about = Schließe die Mission „Frühstück to go“ ab
achievement-8 = Sprenge die Bank
achievement-8-about = Schließe die Mission „Der Kartellüberfall“ ab
achievement-9 = Familienangelegenheiten
achievement-9-about = Schließe die Mission „Kinderspiel“ ab
achievement-10 = DWNFALL
achievement-10-about = Schließe die Mission „Headliners“ ab
achievement-11 = Hi-Jacked
achievement-11-about = Schließe die Mission „VCIA-Showdown“ ab
achievement-12 = Der Schneesturm
achievement-12-about = Schließe die Mission „Operation: Savage Glory“ ab
achievement-13 = A Long Road
achievement-13-about = Erreiche 100 % Fortschritt
achievement-14 = Cunning Stunts
achievement-14-about = Schaffe 250 Stunts
achievement-15 = Von allem etwas
achievement-15-about = Probiere alle 9 Arten von Aktivitäten aus
achievement-16 = Der Scharfschütze
achievement-16-about = Hole 42 Goldmedaillen auf Schießständen
achievement-17 = Top Fun
achievement-17-about = Gewinne an jedem der 14 Orte ein Drohnenrennen
achievement-18 = Cash, nicht Kudos
achievement-18-about = Gewinne 20 verschiedene Rennen
achievement-19 = Aalflüsterer
achievement-19-about = Schlage Cal beim Wettangeln
achievement-20 = Joystickakrobat
achievement-20-about = Spiele eines der Arcade-Spiele durch
achievement-21 = Der Weg zur Besserung
achievement-21-about = Schließe Andys letzte Mission ab
achievement-22 = Das war kein Bootsunfall
achievement-22-about = Schließe Kentons letzte Mission ab
achievement-23 = Der letzte Biker
achievement-23-about = Schließe Billys letzte Mission ab
achievement-24 = Fremde & Freaks
achievement-24-about = Schließe 8 Missionsreihen von Fremden ab
achievement-25 = Angebot & Nachfrage
achievement-25-about = Schließe Randys letzte Mission ab
achievement-26 = Spin On This!
achievement-26-about = Schließe Tyrones letzte Mission ab
achievement-27 = Positive Einstellung
achievement-27-about = Meditiere an allen Meditationsorten
achievement-28 = Freiwild
achievement-28-about = Jage ein einzigartiges Tier für Bret
achievement-29 = Finger weg von meinem Deck
achievement-29-about = Vervollständige 3 Sammelkarten-Sets
achievement-30 = Du WAiNKer!
achievement-30-about = Benutze WAiNK an 100 Orten
achievement-31 = Noch eine Sache
achievement-31-about = Schaffe 50 Herausforderungen
achievement-32 = Hot Together
achievement-32-about = Werde mit deinem Partner 4 Fahndungssterne los
achievement-33 = Frustshoppen
achievement-33-about = Überfalle gesucht mit deinem Partner 3 Läden hintereinander
achievement-34 = Von 0 auf 100
achievement-34-about = Scanne 100 Fahrzeuge mit WAiNK
achievement-35 = Revolverheld
achievement-35-about = Schalte 5 Gegner in einem einzigen Kampffokus aus
achievement-36 = Catch Me If You Can
achievement-36-about = Hebe mit einem am Flughafen gestohlenen Linienflugzeug ab
achievement-37 = Panzer-Challenge
achievement-37-about = Schalte Gegner aus einem gestohlenen Panzer aus
achievement-38 = Diebische Elster
achievement-38-about = Raube ein Juweliergeschäft unbemerkt aus
achievement-39 = Maximale Abhebung
achievement-39-about = Raube 5 Banktresore aus und entkomme
achievement-40 = Eine klassische Blitzaktion
achievement-40-about = Raube einen Geldtransporter aus und entkomme
achievement-41 = Der Goodtime State
achievement-41-about = Erkunde ganz Leonida
achievement-42 = Schädlingsbekämpfung
achievement-42-about = Raube ein Versteck jeder der 9 Gangs aus
achievement-43 = Am Anfang …
achievement-43-about = Trinke einen Cocktail am Ocean Beach
achievement-44 = Capital Offense
achievement-44-about = Fahre mit der blauen Banshee durch das Schaufenster des Autohauses
achievement-45 = Lass uns bowlen gehen
achievement-45-about = Raube das Kingpin Bowling aus und entkomme
achievement-46 = Persönliche Bestleistung
achievement-46-about = Bringe die Stärke von Jason und Lucia auf das Maximum
achievement-47 = Taten sagen mehr als Worte
achievement-47-about = Tu 500 Dinge, die dein Kriminalprofil verändern
achievement-48 = Weil's dumm gelaufen ist
achievement-48-about = Wiederhole den Überfall des Prologs nur mit Lucia, flieh zu Fuß
achievement-49 = Die Wahrheit ist da draußen
achievement-49-about = Finde heraus, was nachts auf dem Land erscheint
achievement-50 = Strike
achievement-50-about = Tritt in 60 Sekunden 10 Passanten vom Motorrad aus
achievement-51 = Kleinvieh macht auch Mist
achievement-51-about = Wasche 250.000 $
achievement-52 = Gönn dir
achievement-52-about = Gib 100.000 $ in Läden aus
achievement-53 = Little Boxes
achievement-53-about = Besitze alle 8 Garagen
achievement-54 = Kommt sofort, Bro
achievement-54-about = Registriere 10 Fahrzeuge bei Scooter Bros.

## The launcher: the converted game files packed again

launcher-repack-title = Spieldateien verbessern
launcher-repack-intro = Die konvertierten Spieldateien werden in eine neuere Form gebracht, die das Spiel weniger ruckeln lassen kann.
launcher-repack-work = Umwandlung in die neuere Form
launcher-repack-checking = Prüfung der Dateien: der letzte Lauf brach ab
launcher-repack-reclaiming = Speicherplatz wird freigegeben
launcher-repack-getting-ready = Vorbereitung
launcher-repack-done = { $done } von { $total } GB
launcher-repack-time-left = Noch etwa { $minutes } min
launcher-repack-time-soon = Restzeit wird berechnet
launcher-why-button = Warum dauert das so lange?
launcher-why-title = Warum das so lange dauert
launcher-repack-why-work = Die schon konvertierten Texturen und Weltdaten werden neu gepackt, damit der Prozessor sie beim Spielen schneller öffnet. Alles wird entpackt, neu gepackt und Stück für Stück geprüft: bis zu etwa 257 GB.
launcher-repack-why-once = Das passiert nur einmal. Du kannst anhalten, spielen und später weitermachen. Andere Programme bremsen es; mit mehr Prozessor (oben) geht es schneller.
launcher-repack-keeps = Du kannst jederzeit anhalten. Fertiges bleibt erhalten, und du kannst spielen, bevor der Rest fertig ist.
launcher-repack-offer = Die konvertierten Spieldateien können in eine neuere Form gebracht werden, die das Spiel weniger ruckeln lassen kann. Das dauert etwa { $minutes } min.
launcher-repack-button = Verbessern
launcher-repack-confirm = Es braucht etwa { $needed } GB freien Speicher, und die Dateien wachsen um etwa { $grows } GB. Du kannst jederzeit anhalten und vorher schon spielen.
launcher-repack-start = Starten
launcher-repack-short = Die konvertierten Spieldateien können in eine neuere Form gebracht werden, aber das braucht etwa { $needed } GB freien Speicher. Ihr Laufwerk hat { $free } GB.
launcher-repack-finished = Die Spieldateien haben jetzt die neuere Form.
launcher-repack-stopped = Fertiges bleibt erhalten, und du kannst spielen. Der Knopf unten macht mit dem Rest weiter.

## The launcher: why "Low video memory" is on or off

launcher-low-memory-on = Ein: Diese Karte hat { $size } GB.
launcher-low-memory-off = Aus: Diese Karte hat { $size } GB.
launcher-low-memory-large = Diese Karte hat { $size } GB. Mit mehr als 8 GB ist es beim ersten Start aus.
launcher-low-memory-small = Diese Karte hat { $size } GB. Mit 8 GB oder weniger ist es beim ersten Start ein, außer wenn die Grafik im Prozessor sitzt.
launcher-low-memory-open = Der nächste Start des Spiels schaltet es bei einer Karte mit 8 GB oder weniger ein. Diese Karte hat { $size } GB.
launcher-low-memory-unknown = Der Speicher der Grafikkarte konnte nicht gelesen werden.
