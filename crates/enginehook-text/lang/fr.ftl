### EngineHook: Français (fr). The source of every text is en.ftl; docs/translating.md says how
### this file is written, checked and tried. Not checked by a native speaker yet.

## Words used in many places

common-on = Activé
common-off = Désactivé
common-default = Par défaut
common-custom = Personnalisé

## The interface language (this setting)

f10-interface-language = Langue du menu
f10-interface-language-about = Langue de ce menu

## F10: head, pages and the keys at the bottom

f10-tab-graphics = Graphismes
f10-tab-advanced = Avancé
f10-tab-display = Affichage
f10-tab-overlay = Overlay
f10-tab-game = Jeu
f10-tab-achievements = Succès
f10-close = Fermer
f10-warning = Expérimental : ces réglages peuvent faire planter le jeu, abîmer l'image ou le ralentir. Changez-en un à la fois.
f10-experimental = Expérimental : seul le profil { $preset } a été testé
f10-experimental-now =
    { $count ->
        [0] Ici : comme testé
        [one] Ici : { $count } réglage différent
       *[other] Ici : { $count } réglages différents
    }
f10-tried-tested = Testé
f10-tried-experimental = Expérimental
f10-tried-as = Comme { $preset }
f10-note-game = Ces réglages l'emportent sur ce que retient une sauvegarde

f10-key-up-down = Haut Bas
f10-key-left-right = Gauche Droite
f10-key-enter = Entrée
f10-key-del = Suppr
f10-key-tab = Tab
f10-key-shift-up-down = Maj + Haut Bas
f10-key-esc = Échap
f10-does-choose = choisir
f10-does-change = changer
f10-does-default = par défaut
f10-does-next-page = page suivante
f10-does-next-group = groupe suivant
f10-does-close = fermer
f10-pad-dpad = Croix dir.
f10-pad-a = A, Croix
f10-pad-x = X, Carré
f10-pad-shoulders = LB RB, L1 R1
f10-pad-triggers = LT RT, L2 R2
f10-pad-b = B, Rond
f10-does-choose-change = choisir, changer
f10-does-press = appuyer
f10-does-page = page
f10-does-group = groupe
f10-saved-on-closing = Enregistré à la fermeture

## F10: what a row shows

f10-mark-now = Tout de suite
f10-mark-pause = Courte pause
f10-mark-next-start = Prochain lancement
f10-mark-not-used = Pas encore utilisé
f10-mark-locked = Verrouillé
f10-mark-no-effect = Aucun effet
f10-mark-not-available = Indisponible
f10-mark-part-pause = Partie après courte pause
f10-mark-part-next-start = Partie au prochain lancement
f10-reset = Réinit.
f10-show = Afficher
f10-hide = Masquer
f10-default-is = Par défaut : { $value }
f10-now-is = Actuel : { $value }
f10-go-to = Aller à { $setting }
f10-risk-is = Risque : { $risk }
f10-in-game-code = Dans le code du jeu : { $section }
f10-section-video = Vidéo
f10-section-graphics = Graphismes
f10-section-advanced-graphics = Graphismes avancés
f10-value-another = une autre valeur
f10-value-not-read = pas encore lu
f10-value-with-note = { $value } ({ $note })
f10-note-default = par défaut
f10-note-beyond = au-delà
f10-note-none = aucun

f10-applies-now = S'applique tout de suite
f10-applies-part-pause = S'applique tout de suite, en partie après une courte pause
f10-applies-part-next-start = S'applique tout de suite, en partie au prochain lancement du jeu
f10-applies-pause = S'applique après une courte pause : le jeu reconfigure ses graphismes
f10-applies-next-start = S'applique au prochain lancement du jeu
f10-applies-not-used = Enregistré, mais pas encore utilisé par cette version

f10-only-with-fsr4 = Seulement avec l'upscaler FSR 4
f10-only-with-taa = Seulement avec l'AA temporel et sans upscaler
f10-only-with-first-person = Seulement avec la vue à la première personne activée
f10-no-shading-rate = Cette carte graphique n'a pas le variable rate shading
f10-no-fsr4 = FSR 4 n'est pas disponible sur cette carte
f10-own-refused = Votre propre upscaler n'a pas démarré, voyez le journal

## F10: buttons that are no setting

f10-give-back = Réinitialiser tous les réglages graphiques
f10-give-back-about = Chaque réglage graphique revient à sa valeur par défaut, les réglages avancés aussi
f10-reset-advanced = Réinitialiser les réglages avancés
f10-reset-advanced-about = Les réglages de cette page reviennent à leurs valeurs par défaut
f10-unsupported = Sans effet ou incertains
f10-unsupported-about = Ce que le jeu ne lit pas, ce qui est incertain et ce qu'une autre ligne décide
f10-unsupported-count = Sans effet ou incertains ({ $count })
f10-unsupported-short = Sans effet
f10-window-mode = Mode de fenêtre
f10-window-mode-about = Fenêtre, ou sans bordure sur tout l'écran, jusqu'à la fermeture
f10-to-full-screen = Passer en plein écran
f10-to-window = Passer en fenêtre
f10-press-again = Appuyez encore pour le faire
f10-profile-note = La résolution et la limite d'images restent telles quelles
f10-preset-note = Expérimental : les niveaux des deux pages

## F10: the line at the bottom when something went wrong

f10-status-file-unused = { $file } : { $error } (valeurs par défaut utilisées)
f10-status-line-unused = { $file } : { $error } (ligne non utilisée)
f10-status-not-saved = non enregistré : { $error }
f10-status-not-applied = Non appliqué : { $why } ({ $name })
f10-status-graphics-refused = réglages graphiques non appliqués : { $name }
f10-status-hdr-changed = Le HDR de l'écran a changé : le jeu suivra au prochain démarrage
f10-scaling = Rendu { $render } -> Sortie { $output } ({ $how })
f10-scaling-native = natif
f10-scaling-by = { $name }, { $percent } %
f10-scaling-by-active = { $name }, { $percent } % ; actif : { $active }
f10-scaling-own = votre upscaler

## F10: the headings of the graphics settings

f10-group-audio = Audio
f10-group-distances = Distances et textures
f10-group-light = Lumière et ombres
f10-group-water = Eau et reflets
f10-group-people = Passants et caméra
f10-group-behaviour = IA et physique
f10-group-system = Carte et écran
f10-group-screen-effects = Effets d'écran

## F10: the port's own settings

f10-fps-cap = Limite d'images
f10-fps-cap-about = Maximum d'images par seconde ; Auto suit l'écran
f10-fps-uncapped = Sans limite
f10-present = Présentation
f10-present-about = Sans V-sync : délai minimal ; tearing sur un écran sans VRR
f10-present-without-vsync = Sans V-sync (VRR)
f10-present-vsync = V-sync
f10-output = Résolution de sortie
f10-output-about = Taille de l'image que vous voyez ; 5120 x 2880 demande un upscaler
f10-upscaler = Upscaler
f10-upscaler-native = Désactivé (natif)
f10-upscaler-native-about = Pas d'upscaling, jusqu'à 3840 x 2160 : rendu à la résolution de sortie
f10-upscaler-rockstar = Rockstar (celui du jeu)
f10-upscaler-rockstar-about = L'upscaler TAA du jeu : scène aux 2/3, TAA jusqu'à la sortie
f10-upscaler-fsr4-about = AMD FSR 4 à la place du TAA du jeu, à l'échelle de rendu
f10-upscaler-own = Votre propre upscaler
f10-upscaler-own-about = L'upscaler que vous avez installé, à la place du TAA du jeu
f10-upscaler-own-model = Votre propre upscaler choisit son modèle : laissez sur Auto
f10-render-scale = Échelle de rendu
f10-render-scale-about = Part de la résolution de sortie que FSR 4 calcule ; plus bas, c'est plus rapide
f10-scale-native = 100 % (natif)
f10-scale-game = 67 % (celle du jeu)
f10-scale-100 = 100 %
f10-scale-77 = 77 % (Ultra qualité)
f10-scale-67 = 67 % (Qualité)
f10-scale-59 = 59 % (Équilibré)
f10-scale-50 = 50 % (Performance)
f10-fsr4-model = Modèle FSR 4
f10-fsr4-model-about = Auto laisse AMD choisir le modèle qui convient à la carte graphique
f10-auto = Auto
f10-auto-amd = Auto (AMD)
f10-language = Langue
f10-language-about = Langue des textes et des menus du jeu
f10-language-auto = Auto (Windows)
f10-subtitles = Sous-titres
f10-subtitles-about = Ce que disent les personnages, en texte
f10-anti-lag-about = AMD seulement : moins de latence quand la carte graphique est la limite
f10-first-person = Vue à la première personne
f10-first-person-about = Activé : une touche la bascule, B si vous n'en avez pas choisi d'autre
f10-first-person-fov = Champ de vision à la première personne
f10-first-person-fov-about = Ce que vous voyez sur les côtés à pied ; les lunettes de visée ne changent pas
f10-fov-game = Celui du jeu
f10-fov-degrees = { $degrees } degrés
f10-perf-overlay = Overlay de performances
f10-perf-overlay-about = Compact ajoute temps d'image et 1 % low ; Complet, charge et mémoire
f10-perf-fps = FPS seuls
f10-perf-compact = Compact
f10-perf-full = Complet
f10-text-size = Taille du texte
f10-text-size-about = Taille du texte du menu
f10-size-small = Petit
f10-size-medium = Moyen
f10-size-large = Grand
f10-counter-corner = Position du compteur
f10-counter-corner-about = Le coin de l'écran pour le compteur et ses messages
f10-corner-top-left = En haut à gauche
f10-corner-top-right = En haut à droite
f10-corner-bottom-left = En bas à gauche
f10-corner-bottom-right = En bas à droite
f10-counter-size = Taille du compteur
f10-counter-size-about = Taille du compteur et de ses messages ; elle suit la hauteur de l'écran
f10-preset = Tous les niveaux de qualité
f10-preset-about = Expérimental : les niveaux principaux des deux pages
f10-profile = Profil de console
f10-profile-about = Graphismes comme sur cette console ; résolution et limite d'images restent
f10-low-memory = Peu de mémoire vidéo
f10-low-memory-about = Pour cartes de 8 Go : ombres des lampes et miroirs plus grossiers, moins de VRAM
f10-texture-detail = Détail des textures
f10-texture-detail-about = À quelle distance les textures s'adoucissent
f10-grass-distance = Distance de l'herbe
f10-grass-distance-about = Où l'herbe s'arrête
f10-world-distances = Sol et environs
f10-world-distances-about = Où le sol et les environs passent à des modèles simples

f10-effect-depth-of-field = Profondeur de champ
f10-effect-depth-of-field-about = Flou de ce qui n'est pas net, aussi dans les cinématiques
f10-effect-vignette = Vignettage
f10-effect-vignette-about = Coins plus sombres en permanence
f10-effect-dark-edges = Bords d'écran sombres
f10-effect-dark-edges-about = Un dégradé sombre le long des bords, en plus du vignettage
f10-effect-heat-haze = Brume de chaleur
f10-effect-heat-haze-about = L'air qui ondule au-dessus de la chaleur ; brouillard et lumière restent
f10-effect-aim-vignette = Vignettage en visée
f10-effect-aim-vignette-about = Coins plus sombres en visant ou en allant vite

## F10: values of the game's graphics settings

f10-level-low = Bas
f10-level-medium = Moyen
f10-level-high = Élevé
f10-level-ultra = Ultra
f10-value-reduced = Réduit
f10-value-full = Entier
f10-value-half = Moitié
f10-value-between = Entre les deux
f10-value-quarter = Quart
f10-value-eighth = Huitième
f10-value-normal = Normal
f10-value-double = Double

## F10: why a row of the game's settings is not an ordinary one

f10-state-unread = Aucun effet trouvé : rien dans le jeu ne le lit
f10-state-reset-only = Aucun effet trouvé : un changement ne cause qu'une réinitialisation des images
f10-state-unseen = Aucun effet visible connu
f10-risk-may-crash = Peut faire planter le jeu
f10-risk-beyond = Ses valeurs « au-delà » sortent de la plage du menu du jeu
f10-state-set-by-output = Fixé par Résolution de sortie
f10-state-port-chooses = Le port le choisit avec ses propres réglages d'affichage

f10-cost-gpu = Plus haut coûte plus de temps GPU
f10-cost-memory = Plus haut prend plus de mémoire vidéo
f10-cost-both = Plus haut coûte du temps GPU et de la mémoire vidéo
f10-cost-processor = Plus bas donne moins de travail au processeur
f10-cost-on-gpu = Activé coûte du temps GPU
f10-cost-on-both = Activé coûte du temps GPU et de la mémoire vidéo
f10-cost-on-processor = Activé donne moins de travail au processeur
f10-cost-fewer = Plus haut dessine moins et économise du temps GPU
f10-cost-lower-gpu = Plus bas coûte plus de temps GPU
f10-cost-full-memory = Plein prend plus de mémoire vidéo
f10-cost-full-gpu = Plein coûte le plus de temps GPU
f10-cost-darker = Plus haut les rend plus sombres
f10-cost-blur = Plus haut rend plus flou
f10-cost-draw-distance = Plus bas est plus rapide et libère jusqu'à 390 Mo environ
f10-cost-sun = Ultra coûte le plus de temps GPU ; Moyen le moins, pas Bas
f10-cost-strength = 0 la désactive ; les autres coûtent le même temps GPU
f10-cost-upgrades = Plus haut : nettes plus tôt, mais une image peut durer plus
f10-cost-rt-structure = Bas libère environ 120 Mo, mais était plus lent à notre essai
f10-cost-shading = Activé économise 0,1 à 0,6 ms par image
f10-cost-triple = Activé prend 63 Mo de plus en 4K ; aucun gain constaté
f10-cost-grass = Plus près économise 0,1 à 0,2 ms de GPU avec la ligne suivante
f10-cost-nearer = Plus près économise du temps GPU
f10-cost-texture-detail = 50 % libère environ 245 Mo de mémoire vidéo

## Names of techniques (LOD, BVH, RT, TAA, MSAA, FSR) stay as they are.

f10-knob-ambient-lighting = Éclairage ambiant
f10-knob-ambient-lighting-about = Ombre douce dans les coins et là où les objets se touchent

f10-knob-sun-cascades = Ombres du soleil
f10-knob-sun-cascades-about = Netteté des ombres du soleil

f10-knob-global-illumination = Illumination globale
f10-knob-global-illumination-about = Lumière renvoyée par les objets, et reflets

f10-knob-hair = Cheveux
f10-knob-hair-about = Mèches de cheveux ; visible avec beaucoup de cheveux de près

f10-knob-lighting = Éclairage
f10-knob-lighting-about = Bas éteint certaines parties de la lumière

f10-knob-local-light-maps = Ombres des lumières locales
f10-knob-local-light-maps-about = Netteté des ombres des lampes

f10-knob-planar-reflections = Miroirs
f10-knob-planar-reflections-about = Qualité des miroirs ; visible seulement avec un miroir en vue

f10-knob-particles = Particules
f10-knob-particles-about = Fumée, étincelles et feu

f10-knob-reflections = Reflets
f10-knob-reflections-about = Cartes de reflets : Bas 128 px, Élevé 256 px

f10-knob-taa = AA temporel
f10-knob-taa-about = Lisse les contours ; Désactivé les laisse en escalier

f10-knob-tessellation = Tessellation
f10-knob-tessellation-about = Relief des sols et murs irréguliers ; visible de près

f10-knob-decals = Décalques
f10-knob-decals-about = À quelle distance apparaissent les marques, comme les impacts de balles

f10-knob-particle-lighting = Éclairage des particules
f10-knob-particle-lighting-about = Comment la fumée et la poussière prennent la lumière

f10-knob-scattering-volume = Volume de diffusion
f10-knob-scattering-volume-about = Diffusion de la lumière dans l'air

f10-knob-terrain = Terrain
f10-knob-terrain-about = Netteté du sol ; visible en déplacement rapide

f10-knob-terrain-sun-maps = Ombres du terrain
f10-knob-terrain-sun-maps-about = Ombres que projette le terrain

f10-knob-trees = Arbres
f10-knob-trees-about = Arbres dans le vent et dans les reflets ; visible en mouvement

f10-knob-imposters = Imposteurs
f10-knob-imposters-about = Netteté des images plates qui remplacent les objets lointains

f10-knob-volumetrics-lighting = Éclairage volumétrique
f10-knob-volumetrics-lighting-about = Finesse de la lumière qui traverse le brouillard

f10-knob-volumetrics-raymarch = Raymarch volumétrique
f10-knob-volumetrics-raymarch-about = Douceur du brouillard et des rayons de lumière

f10-knob-water-lighting = Éclairage de l'eau
f10-knob-water-lighting-about = Comment l'eau est éclairée

f10-knob-water-reflections = Reflets sur l'eau
f10-knob-water-reflections-about = Reflets sur l'eau

f10-knob-water-refraction = Réfraction de l'eau
f10-knob-water-refraction-about = Ce qu'on voit à travers l'eau

f10-knob-water-simulation = Simulation de l'eau
f10-knob-water-simulation-about = Finesse du mouvement de l'eau : vagues et rides

f10-knob-water-tessellation = Tessellation de l'eau
f10-knob-water-tessellation-about = Finesse du relief de la surface de l'eau
f10-knob-water-tessellation-risk = Ultra sort de la plage du menu du jeu

f10-knob-rt-structure = Structure RT (BVH)
f10-knob-rt-structure-about = Finesse du monde vu par le ray tracing

f10-knob-rt-sun = Qualité RT du soleil
f10-knob-rt-sun-about = Au-dessus de Bas, ombres du soleil en ray tracing

f10-knob-alpha-transmission = Lumière à travers le feuillage
f10-knob-alpha-transmission-about = Lumière à travers le feuillage ; Bas l'omet sur les petites choses

f10-knob-hair-simulation = Simulation des cheveux
f10-knob-hair-simulation-about = Mouvement des cheveux ; visible seulement quand ils bougent

f10-knob-texture-streaming = Streaming des textures
f10-knob-texture-streaming-about = Mémoire que le jeu garde pour les textures

f10-knob-grass-sun-occlusion = Ombres de l'herbe
f10-knob-grass-sun-occlusion-about = Ombres de l'herbe ; Bas n'en a pas

f10-knob-draw-distance = Distance d'affichage (LOD)
f10-knob-draw-distance-about = Jusqu'où les objets gardent leur modèle complet

f10-knob-texture-distance = Distance des textures
f10-knob-texture-distance-about = Jusqu'où les textures restent nettes

f10-knob-small-cull = Élimination des petits objets
f10-knob-small-cull-about = Ce qui est plus petit n'est pas dessiné ; 0 dessine tout

f10-knob-texture-upgrades = Améliorations de texture/image
f10-knob-texture-upgrades-about = Seulement la vitesse : textures améliorées en une image

f10-knob-vehicle-detail-bias = Biais de détail des véhicules
f10-knob-vehicle-detail-bias-about = À quelle distance les véhicules se simplifient

f10-knob-screen-space-sun = Occl. solaire screen-space
f10-knob-screen-space-sun-about = Ombres de contact sur les personnes au soleil, de 0 à 1

f10-knob-height-map-sun = Occl. solaire height-map
f10-knob-height-map-sun-about = Ombres sur les terres lointaines ; visible par soleil bas, de 0 à 1

f10-knob-tinted-alpha-occlusion = Occl. des vitres teintées
f10-knob-tinted-alpha-occlusion-about = Ombres colorées du soleil à travers le verre teinté

f10-knob-particle-occlusion = Occlusion solaire des particules
f10-knob-particle-occlusion-about = La fumée et la poussière projettent des ombres au soleil

f10-knob-variable-rate-shading = Variable rate shading
f10-knob-variable-rate-shading-about = L'herbe et d'autres objets sont dessinés plus grossièrement
f10-knob-variable-rate-shading-risk = L'herbe devient plus granuleuse

f10-knob-skin-scattering = Lumière dans la peau
f10-knob-skin-scattering-about = Lumière douce sous la peau ; visible de près

f10-knob-damage-models = Modèles de dégâts
f10-knob-damage-models-about = Modèles des choses endommagées ; visible seulement sur les dégâts

f10-knob-decoration-size = Taille de la cible de décoration
f10-knob-decoration-size-about = Netteté des tatouages et du sang sur les personnes ; visible de près

f10-knob-deep-surface = Surfaces profondes
f10-knob-deep-surface-about = Sol qui cède, comme le sable et la boue

f10-knob-hair-memory = Mémoire des cheveux
f10-knob-hair-memory-about = Mémoire vidéo réservée aux cheveux : environ 47 à 126 Mo

f10-knob-motion-blur = Flou de mouvement
f10-knob-motion-blur-about = Flou des mouvements rapides ; rien si rien ne bouge

f10-knob-motion-blur-limit = Limite du flou de mouvement
f10-knob-motion-blur-limit-about = Le flou le plus long ; demande Flou de mouvement et du mouvement

f10-knob-motion-blur-strength = Force du flou de mouvement
f10-knob-motion-blur-strength-about = Force du flou ; demande Flou de mouvement et du mouvement

f10-knob-surface-relief = Relief des surfaces
f10-knob-surface-relief-about = Relief dessiné dans les surfaces plates (parallaxe)

f10-knob-rt-local = Ombres RT des lampes
f10-knob-rt-local-about = Au-dessus de Bas, ombres des lampes en ray tracing

f10-knob-rt-far-lights = Ombres RT des lumières lointaines
f10-knob-rt-far-lights-about = Ombres des lampes lointaines ; soleil RT au-dessus de Bas

f10-knob-see-through-shadows = Taille des ombres transparentes
f10-knob-see-through-shadows-about = Netteté des ombres du verre et du tissu

f10-knob-soft-shadows = Ombres douces
f10-knob-soft-shadows-about = Douceur du bord des ombres du soleil

f10-knob-sharpening = Netteté
f10-knob-sharpening-about = Celle du jeu ; n'agit qu'avec AA temporel et sans upscaler

f10-knob-reflection-samples = Échantillons de reflets
f10-knob-reflection-samples-about = Échantillons des reflets en screen-space

f10-knob-vehicle-textures = Textures des véhicules
f10-knob-vehicle-textures-about = Taille maximale des textures des véhicules

f10-knob-hd-vehicles = Véhicules en plein détail
f10-knob-hd-vehicles-about = Véhicules proches en plein détail

f10-knob-fog-full-size = Brouillard sans limite de taille
f10-knob-fog-full-size-about = Brouillard à 1/2 de la taille de l'image ; Désactivé : 3/8

f10-knob-water-reflection-width = Largeur des reflets de l'eau
f10-knob-water-reflection-width-about = Largeur de la cible des reflets de l'eau, en pixels

f10-knob-water-reflection-height = Hauteur des reflets de l'eau
f10-knob-water-reflection-height-about = Hauteur de la cible des reflets de l'eau, en pixels

f10-knob-water-screen-reflections = Reflets screen-space de l'eau
f10-knob-water-screen-reflections-about = Reflets en screen-space sur l'eau

f10-knob-water-waves = Vagues de surface de l'eau
f10-knob-water-waves-about = Finesse des vagues à la surface de l'eau

f10-knob-weapon-textures = Textures des armes
f10-knob-weapon-textures-about = Taille maximale des textures des armes

f10-knob-time-cycle = Qualité de l'heure du jour
f10-knob-time-cycle-about = Un niveau de la lumière et de la météo au fil de la journée

f10-knob-mip-bias = Biais de netteté des textures
f10-knob-mip-bias-about = Sous 0, les textures sont plus nettes et scintillent davantage

f10-knob-texture-distance-near = Dist. textures, mat. fins
f10-knob-texture-distance-near-about = Distance des textures des matériaux marqués élevés

f10-knob-texture-distance-medium = Dist. textures, mat. moyens
f10-knob-texture-distance-medium-about = Distance des textures des matériaux marqués moyens

f10-knob-texture-distance-low = Dist. textures, mat. simples
f10-knob-texture-distance-low-about = Distance des textures des matériaux marqués bas

f10-knob-texture-distance-buildings = Dist. textures, bâtiments
f10-knob-texture-distance-buildings-about = Distance des textures des bâtiments

f10-knob-texture-distance-objects = Dist. textures, objets
f10-knob-texture-distance-objects-about = Distance des textures des objets

f10-knob-texture-distance-hd = Dist. textures, modèles HD
f10-knob-texture-distance-hd-about = Distance des textures des modèles en plein détail

f10-knob-texture-distance-orphan-hd = Dist. textures, HD isolés
f10-knob-texture-distance-orphan-hd-about = Distance des textures des modèles HD sans modèles lointains

f10-knob-texture-distance-lod = Dist. textures, modèles lointains
f10-knob-texture-distance-lod-about = Distance des textures des modèles lointains (LOD)

f10-knob-texture-distance-slod1 = Dist. textures, lointains 1
f10-knob-texture-distance-slod1-about = Distance des textures des modèles plus lointains, palier 1

f10-knob-texture-distance-slod2 = Dist. textures, lointains 2
f10-knob-texture-distance-slod2-about = Distance des textures des modèles plus lointains, palier 2

f10-knob-texture-distance-slod3 = Dist. textures, lointains 3
f10-knob-texture-distance-slod3-about = Distance des textures des modèles plus lointains, palier 3

f10-knob-texture-distance-slod4 = Dist. textures, lointains 4
f10-knob-texture-distance-slod4-about = Distance des textures des modèles plus lointains, palier 4

f10-knob-lens-flare-size = Taille des lens flares
f10-knob-lens-flare-size-about = Taille à laquelle les lens flares sont dessinés

f10-knob-triple-buffering = Triple tampon
f10-knob-triple-buffering-about = Le jeu alterne 3 images au lieu de 2

f10-knob-fullscreen-size = Résolution en plein écran
f10-knob-fullscreen-size-about = Taille de l'image

f10-knob-frame-rate-limit = Limite d'images par seconde
f10-knob-frame-rate-limit-about = Maximum d'images par seconde
f10-knob-frame-rate-limit-state = Fixé par Limite d'images

f10-knob-vertical-sync = V-sync
f10-knob-vertical-sync-about = Attente de l'écran
f10-knob-vertical-sync-state = Fixé par Présentation

f10-knob-ui-overlay = Image séparée de l'interface
f10-knob-ui-overlay-about = L'interface dessinée à sa propre taille

f10-knob-ui-size = Résolution de l'interface
f10-knob-ui-size-about = Taille à laquelle l'interface est dessinée

f10-knob-windowed = Fenêtré
f10-knob-windowed-about = Fenêtre ou plein écran
f10-knob-windowed-state = Toujours une fenêtre, de la taille de Résolution de sortie

f10-knob-windowed-size = Résolution de la fenêtre
f10-knob-windowed-size-about = Taille de la fenêtre

f10-knob-ai-behaviour = Comportement de l'IA
f10-knob-ai-behaviour-about = Comportement des personnages

f10-knob-ai-components = Composants de l'IA
f10-knob-ai-components-about = Parties de l'esprit des personnages

f10-knob-ai-motion = Mouvement de l'IA
f10-knob-ai-motion-about = À quelle distance les gens bougent avec tous les détails

f10-knob-ai-time-slices = Fréquence de l'IA
f10-knob-ai-time-slices-about = Fréquence de pensée des nouveaux passants : 10 à 25 par seconde

f10-knob-audio-voices = Budget de voix
f10-knob-audio-voices-about = Nombre de sons joués à la fois

f10-knob-audio-ambisonics = Budget d'ambiance surround
f10-knob-audio-ambisonics-about = Quantité d'ambiance sonore jouée à la fois

f10-knob-audio-groups = Groupes d'environnements sonores
f10-knob-audio-groups-about = Nombre de sons qui ont l'écho de leur propre lieu

f10-knob-audio-metrics = Détail de l'environnement sonore
f10-knob-audio-metrics-about = Finesse du calcul de l'écho d'un lieu

f10-knob-audio-slow-updates = Moins de mises à jour des sons
f10-knob-audio-slow-updates-about = Les sons suivent leur source moins souvent

f10-knob-physics = Physique
f10-knob-physics-about = Bas et Moyen sont plus simples ; l'image ne change pas
f10-knob-physics-risk = En dessous d'Élevé, les objets peuvent bouger autrement

f10-knob-anisotropic-filtering = Filtrage anisotrope
f10-knob-anisotropic-filtering-about = Netteté des routes et des murs vus de biais

f10-knob-fsr-sharpening = Netteté de FSR 4
f10-knob-fsr-sharpening-about = Netteté que FSR 4 ajoute à son image ; 1 est la plus forte

f10-knob-fur = Fourrure
f10-knob-fur-about = Épaisseur de la fourrure

f10-knob-people-textures = Textures des personnes
f10-knob-people-textures-about = Taille maximale des textures des personnes

f10-knob-people-prop-textures = Textures des objets des personnes
f10-knob-people-prop-textures-about = Netteté de ce que les gens portent

f10-knob-rt-moving-things = Ombres RT en mouvement
f10-knob-rt-moving-things-about = Choses en mouvement dans les ombres RT des lampes, la nuit ; le RT reste actif

f10-knob-long-shadows = Ombres longues
f10-knob-long-shadows-about = Ombres qui portent plus loin

f10-knob-sharpening-strength = Force de la netteté
f10-knob-sharpening-strength-about = Force de la netteté du jeu, de 0 à 1

f10-knob-map-smoothing = Lissage des bords de la carte
f10-knob-map-smoothing-about = Lissage des bords (MSAA) de la carte

f10-knob-graphics-card = Carte graphique
f10-knob-graphics-card-about = La carte avec laquelle le jeu dessine

f10-knob-monitor = Moniteur
f10-knob-monitor-about = Le moniteur sur lequel le jeu s'affiche

hud-real = FPS réels
hud-displayed = affichés
hud-low = 1 % low
hud-compiling = Compilation des shaders
hud-left = { $count } restants
hud-pipelines = Compilation des pipelines
hud-ready = Shaders prêts
hud-loading = Chargement
hud-recording = Enregistrement des images
hud-saved = Journal des images enregistré
hud-not-saved = Journal des images non écrit : le journal dit pourquoi
hud-unlocked = Succès déverrouillé
hud-found = { $count ->
    [one] { $count } succès trouvé dans votre sauvegarde
   *[other] { $count } succès trouvés dans votre sauvegarde
}

achievement-grade-platinum = Platine
achievement-grade-gold = Or
achievement-grade-silver = Argent
achievement-grade-bronze = Bronze
achievement-hidden = Succès caché
achievement-hidden-about = Visible une fois débloqué

f10-achievements-show = Afficher les succès cachés
f10-achievements-show-about = Aussi les noms des succès cachés pas encore débloqués, et ce qu'il faut faire
f10-achievements-show-ask = Ils racontent des parties de l'histoire avant que vous les jouiez. Appuyez encore pour les afficher
f10-achievements-cover = Masquer les succès cachés
f10-achievements-cover-about = Masque à nouveau les noms de ceux qui ne sont pas encore débloqués, et ce qu'il faut faire
f10-achievements-count = { $unlocked } sur { $all } débloqués · { $score } sur { $most } G
f10-achievements-not-kept = Les succès ne sont pas enregistrés : le journal dit pourquoi
f10-achievement-unlocked = Débloqué le { $day }
f10-achievement-found = Dans la sauvegarde le { $day }
f10-achievement-locked = Verrouillé

## The game's achievements: the names are the game's own ones, what to do is in our words

achievement-1000 = C'est le prix de Vice City !
achievement-1000-about = Débloquez tous les autres
achievement-1 = Un goût de paradis
achievement-1-about = Terminez la mission « Partie de pêche »
achievement-2 = Paradis perdu
achievement-2-about = Terminez le chapitre 1 de l'histoire
achievement-3 = N*****s, cul et argent sale
achievement-3-about = Terminez le chapitre 2 de l'histoire
achievement-4 = Vice City, baby !
achievement-4-about = Terminez le chapitre 3 de l'histoire
achievement-5 = Le top du top, Ma
achievement-5-about = Terminez le chapitre 4 de l'histoire
achievement-6 = Faut que tu saches quand descendre
achievement-6-about = Terminez la dernière mission de l'histoire
achievement-7 = Tu me fais confiance ?
achievement-7-about = Terminez la mission « Course matinale »
achievement-8 = Faire sauter la banque
achievement-8-about = Terminez la mission « Le coup du cartel »
achievement-9 = La vie de famille
achievement-9-about = Terminez la mission « Jeu d'enfant »
achievement-10 = La chute de DWNPLY
achievement-10-about = Terminez la mission « Têtes d'affiche »
achievement-11 = Détournement
achievement-11-about = Terminez la mission « Trafic aérien »
achievement-12 = Tempête de neige
achievement-12-about = Terminez la mission « Opération Savage Glory »
achievement-13 = Une longue route
achievement-13-about = Atteignez 100 % de progression
achievement-14 = Casse-cou jusqu'au bout
achievement-14-about = Réalisez 250 cascades
achievement-15 = Touche-à-tout
achievement-15-about = Essayez les 9 types d'activités
achievement-16 = Le Flingueur
achievement-16-about = Gagnez 42 médailles d'or aux stands de tir
achievement-17 = Top Fun
achievement-17-about = Gagnez une course de drones sur chacun des 14 lieux
achievement-18 = L'argent, pas la reconnaissance
achievement-18-about = Gagnez 20 courses différentes
achievement-19 = Joli coup de canne
achievement-19-about = Battez Cal à un défi de pêche
achievement-20 = As du manche
achievement-20-about = Finissez un des jeux d'arcade
achievement-21 = La route vers le rétablissement
achievement-21-about = Terminez la dernière mission d'Andy
achievement-22 = C'était pas un accident de bateau
achievement-22-about = Terminez la dernière mission de Kenton
achievement-23 = Cavalier seul
achievement-23-about = Terminez la dernière mission de Billy
achievement-24 = Inconnus et détraqués
achievement-24-about = Terminez 8 séries de missions d'inconnus
achievement-25 = L'offre et la demande
achievement-25-about = Terminez la dernière mission de Randy
achievement-26 = Spin On This !
achievement-26-about = Terminez la dernière mission de Tyrone
achievement-27 = Faut rester positifs
achievement-27-about = Méditez sur tous les lieux de méditation
achievement-28 = Go élan
achievement-28-about = Chassez un animal unique pour Bret
achievement-29 = Cartes sur table
achievement-29-about = Complétez 3 séries de cartes à collectionner
achievement-30 = Coup de WAiNKeur
achievement-30-about = Utilisez WAiNK dans 100 lieux
achievement-31 = Une dernière chose
achievement-31-about = Terminez 50 défis
achievement-32 = Des étoiles plein les yeux
achievement-32-about = Semez 4 étoiles de recherche avec votre partenaire
achievement-33 = Shopping thérapeutique
achievement-33-about = Braquez 3 magasins d'affilée, toujours recherché, avec votre partenaire
achievement-34 = Ça roule
achievement-34-about = Scannez 100 véhicules avec WAiNK
achievement-35 = Pro de la gâchette
achievement-35-about = Éliminez 5 ennemis en une seule concentration de combat
achievement-36 = Arrête-moi si tu peux
achievement-36-about = Décollez avec un avion de ligne volé à l'aéroport
achievement-37 = Arrête ton char
achievement-37-about = Éliminez des ennemis depuis un char volé
achievement-38 = Vol furtif
achievement-38-about = Braquez une bijouterie sans vous faire repérer
achievement-39 = Plafond de retrait
achievement-39-about = Braquez 5 coffres de banque et prenez la fuite
achievement-40 = Coup classique de l'attaque éclair
achievement-40-about = Braquez un fourgon blindé et prenez la fuite
achievement-41 = L'État du Bonheur
achievement-41-about = Explorez tout le Leonida
achievement-42 = Lutte contre les nuisibles
achievement-42-about = Braquez un repaire de chacun des 9 gangs
achievement-43 = Au début…
achievement-43-about = Buvez un cocktail à Ocean Beach
achievement-44 = Capital mal acquis
achievement-44-about = Sortez par la vitrine d'un concessionnaire avec la Banshee bleue
achievement-45 = On va au bowling
achievement-45-about = Braquez le Kingpin Bowling et prenez la fuite
achievement-46 = Record personnel
achievement-46-about = Montez au maximum la force de Jason et de Lucia
achievement-47 = Les actes sont plus forts
achievement-47-about = Faites 500 actions qui changent votre profil criminel
achievement-48 = Pas de bol, j'imagine
achievement-48-about = Refaites le braquage du prologue avec Lucia seule et fuyez à pied
achievement-49 = La vérité est ailleurs
achievement-49-about = Découvrez ce qui apparaît la nuit à la campagne
achievement-50 = Décatombe
achievement-50-about = Frappez du pied 10 passants depuis une moto en 60 secondes
achievement-51 = Pas de petit profit
achievement-51-about = Blanchissez 250 000 $
achievement-52 = Faites-vous plaisir
achievement-52-about = Dépensez 100 000 $ dans les magasins
achievement-53 = Petits boxes
achievement-53-about = Possédez les 8 garages
achievement-54 = De service
achievement-54-about = Enregistrez 10 véhicules chez Scooter Bros.

## The launcher: the converted game files packed again

launcher-repack-title = Amélioration des fichiers du jeu
launcher-repack-intro = Les fichiers de jeu convertis passent à une forme plus récente, qui peut réduire les saccades.
launcher-repack-work = Conversion vers la forme plus récente
launcher-repack-checking = Vérification des fichiers : la dernière fois a été coupée
launcher-repack-reclaiming = Libération d'espace disque
launcher-repack-getting-ready = Préparation
launcher-repack-done = { $done } sur { $total } Go
launcher-repack-time-left = Encore { $minutes } min environ
launcher-repack-time-soon = Calcul du temps restant
launcher-why-button = Pourquoi est-ce si long ?
launcher-why-title = Pourquoi c'est si long
launcher-repack-why-work = Les textures et les données du monde, déjà converties, sont recompressées sous une forme que le processeur ouvre plus vite pendant le jeu. Tout est ouvert, recompressé et vérifié morceau par morceau : jusqu'à 257 Go environ.
launcher-repack-why-once = Cela n'arrive qu'une fois. Vous pouvez arrêter, jouer et continuer plus tard. Les autres programmes ralentissent ; avec plus de processeur, ci-dessus, c'est plus rapide.
launcher-repack-keeps = Vous pouvez arrêter à tout moment. Ce qui est fait est gardé, et vous pouvez jouer avant la fin.
launcher-repack-offer = Les fichiers de jeu convertis peuvent passer à une forme plus récente, qui peut réduire les saccades. Cela prend environ { $minutes } min.
launcher-repack-button = Améliorer
launcher-repack-confirm = Il faut environ { $needed } Go d'espace libre, et les fichiers grossissent d'environ { $grows } Go. Vous pouvez arrêter à tout moment et jouer avant la fin.
launcher-repack-start = Démarrer
launcher-repack-short = Les fichiers de jeu convertis peuvent passer à une forme plus récente, mais il faut environ { $needed } Go d'espace libre. Leur disque en a { $free }.
launcher-repack-finished = Les fichiers du jeu sont dans la forme plus récente.
launcher-repack-stopped = Ce qui est fait est gardé, et vous pouvez jouer. Le bouton ci-dessous continue le reste.

## The launcher: why "Low video memory" is on or off

launcher-low-memory-on = Activé : cette carte a { $size } Go.
launcher-low-memory-off = Désactivé : cette carte a { $size } Go.
launcher-low-memory-large = Cette carte a { $size } Go. Avec plus de 8 Go, l'option est désactivée au premier démarrage.
launcher-low-memory-small = Cette carte a { $size } Go. Avec 8 Go ou moins, l'option est activée au premier démarrage, sauf si la partie graphique est intégrée au processeur.
launcher-low-memory-open = Le prochain démarrage du jeu l'active si la carte a 8 Go ou moins. Cette carte a { $size } Go.
launcher-low-memory-unknown = La mémoire de la carte graphique n'a pas pu être lue.
