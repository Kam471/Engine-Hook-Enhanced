### EngineHook: the English texts, the source of every other language.
### How a file is written, checked and tried: docs/translating.md.
###
### A name says where its text stands: f10-... is the settings menu opened
### with F10 in the game, hud-... is drawn over the game's picture,
### launcher-... is the launcher (English only so far: these wait there),
### common-... is used in more than one place.
### "The game" is the game itself; "the port" is this program.

## Words used in many places

common-on = On
common-off = Off
common-default = Default
common-custom = Custom

## The interface language (this setting)

f10-interface-language = Menu language
f10-interface-language-about = Language of this menu

## F10: head, pages and the keys at the bottom

# room: 12
f10-tab-graphics = Graphics
# room: 12
f10-tab-advanced = Advanced
# room: 12
f10-tab-display = Display
# room: 12
f10-tab-overlay = Overlay
# room: 12
f10-tab-game = Game
# room: 12
f10-tab-achievements = Achievements
# room: 10
f10-close = Close
# The one line at the top of the Advanced page.
f10-warning = Warning, not tested: these can crash the game, break the picture or slow it down. Change one at a time.
# The one line at the top of the Graphics page; $preset is a console's name.
f10-experimental = Warning: only the { $preset } preset was tested. Other settings can break things
# At the right end of that line: how many of the game's settings are not as in the tested preset.
# room: 34
f10-experimental-now =
    { $count ->
        [0] Now: as tested
        [one] Now: { $count } setting differs
       *[other] Now: { $count } settings differ
    }
# Under each preset, and beside a setting that is not as in the tested one: one or two words.
# room: 14
f10-tried-tested = Tested
# room: 14
f10-tried-experimental = Experimental
# Under a preset with the same values as the tested one, whose name is $preset.
# room: 14
f10-tried-as = As { $preset }
# Under the rows of the Game page: these settings are stronger than the ones stored in a saved game.
f10-note-game = These win over what a save remembers

# The names of keyboard keys, as printed on the keys.
f10-key-up-down = Up Down
f10-key-left-right = Left Right
f10-key-enter = Enter
f10-key-del = Del
f10-key-tab = Tab
f10-key-shift-up-down = Shift + Up Down
f10-key-esc = Esc
# What a key does: one or two words, there is very little room.
# room: 16
f10-does-choose = choose
# room: 16
f10-does-change = change
# room: 16
f10-does-default = default
# room: 16
f10-does-next-page = next page
# room: 16
f10-does-next-group = next group
# room: 16
f10-does-close = close
# The buttons of a controller: Xbox name, then PlayStation name.
f10-pad-dpad = D-pad
f10-pad-a = A, Cross
f10-pad-x = X, Square
f10-pad-shoulders = LB RB, L1 R1
f10-pad-triggers = LT RT, L2 R2
f10-pad-b = B, Circle
# room: 20
f10-does-choose-change = choose, change
# room: 16
f10-does-press = press
# room: 16
f10-does-page = page
# room: 16
f10-does-group = group
# room: 30
f10-saved-on-closing = Saved on closing

## F10: what a row shows

# When a change takes effect, beside the value. Very little room.
# room: 18
f10-mark-now = At once
# room: 18
f10-mark-pause = Short pause
# room: 18
f10-mark-next-start = Next start
# room: 18
f10-mark-not-used = Not used yet
# room: 18
f10-mark-locked = Locked
# room: 18
f10-mark-no-effect = No effect
# room: 18
f10-mark-not-available = Not available
# room: 30
f10-mark-part-pause = Part after a short pause
# room: 30
f10-mark-part-next-start = Part at the next start
# A small button on a changed row: puts the default back.
# room: 10
f10-reset = Reset
# room: 10
f10-show = Show
# room: 10
f10-hide = Hide
# The value of a row whose value is the game's own.
f10-default-is = Default: { $value }
# The value in use now.
f10-now-is = Now: { $value }
# A button that leads to another setting; $setting is that setting's name.
f10-go-to = Go to { $setting }
# Before the reason why a setting is risky.
f10-risk-is = Risk: { $risk }
# $section is the name of a page of the game's own hidden menu.
f10-in-game-code = In the game's code: { $section }
f10-section-video = Video
f10-section-graphics = Graphics
f10-section-advanced-graphics = Advanced Graphics
f10-value-another = another value
f10-value-not-read = not read yet
# A value with a remark, such as "1 (default)".
f10-value-with-note = { $value } ({ $note })
f10-note-default = default
# A value beyond the range the game's own menu offers.
f10-note-beyond = beyond
f10-note-none = none

f10-applies-now = Applies at once
f10-applies-part-pause = Applies at once, a part after a short pause
f10-applies-part-next-start = Applies at once, a part at the next start of the game
f10-applies-pause = Applies after a short pause: the game sets its graphics up again
f10-applies-next-start = Applies at the next start of the game
f10-applies-not-used = Saved, but not used by this version yet

f10-only-with-fsr4 = Only with the FSR 4 upscaler
f10-only-with-taa = Only with Temporal AA on and no upscaler
f10-only-with-first-person = Only with First person view on
f10-no-shading-rate = This graphics card has no variable rate shading
f10-no-fsr4 = FSR 4 not available on this card
f10-own-refused = Your own upscaler did not start, see the log

## F10: buttons that are no setting

f10-give-back = Reset all graphics settings
f10-give-back-about = Every graphics setting back to its default, also the advanced ones
f10-reset-advanced = Reset advanced settings
f10-reset-advanced-about = The settings of this page back to their defaults
f10-unsupported = No effect, or in doubt
f10-unsupported-about = What the game does not read, what is in doubt, and what another row sets
# The same, with how many such settings there are.
f10-unsupported-count = No effect, or in doubt ({ $count })
# The short name of that part in the list on the left.
# room: 18
f10-unsupported-short = No effect
f10-window-mode = Window mode
f10-window-mode-about = A window, or borderless over the whole screen, until you quit
f10-to-full-screen = Change to full screen
f10-to-window = Change to a window
f10-press-again = Press again to do it
f10-profile-note = Xbox Series X is the safe choice
f10-preset-note = Warning: can cost FPS or look wrong

## F10: the line at the bottom when something went wrong

# $file is the settings file's name, $error says what is wrong with it (in English).
f10-status-file-unused = { $file }: { $error } (defaults in use)
f10-status-line-unused = { $file }: { $error } (line not used)
f10-status-not-saved = not saved: { $error }
# $why says it in words, $name is the technical name for a report.
f10-status-not-applied = Not applied: { $why } ({ $name })
f10-status-graphics-refused = graphics settings not applied: { $name }
# The setting hdr is on, and HDR was turned on or off in Windows since the start.
f10-status-hdr-changed = The screen's HDR changed: the game follows at the next start

# Under the Display rows: from what size to what size the picture is scaled.
# $render and $output are sizes like 2560x1440; $how is one of the next four.
f10-scaling = Render { $render } -> Output { $output } ({ $how })
f10-scaling-native = native
# $name is the upscaler's name (FSR 4, Rockstar TAA, or the text after these).
f10-scaling-by = { $name }, { $percent } %
# $active is the model in use, a technical name.
f10-scaling-by-active = { $name }, { $percent } %; active { $active }
f10-scaling-own = your own upscaler

## F10: the headings of the graphics settings

f10-group-audio = Audio
f10-group-distances = Distances and textures
f10-group-light = Light and shadows
f10-group-water = Water and reflections
f10-group-people = People and camera
f10-group-behaviour = AI and physics
f10-group-system = Card and screen
f10-group-screen-effects = Screen effects

## F10: the port's own settings

f10-fps-cap = Frame cap
f10-fps-cap-about = Most frames per second; Auto follows the monitor's rate
f10-fps-uncapped = Uncapped
# How finished pictures reach the screen ("present" as in graphics programming).
f10-present = Present
f10-present-about = Without V-sync: least delay; tears on a monitor without VRR
f10-present-without-vsync = Without V-sync (VRR)
f10-present-vsync = V-sync
f10-output = Output resolution
f10-output-about = Size of the picture you see; 5120 x 2880 needs an upscaler
f10-upscaler = Upscaler
f10-upscaler-native = Off (native)
f10-upscaler-native-about = No upscaling, up to 3840 x 2160: renders at the output size
f10-upscaler-rockstar = Rockstar (the game's)
f10-upscaler-rockstar-about = The game's own TAA upscaler: scene at 2/3, TAA to output
f10-upscaler-fsr4-about = AMD FSR 4 in place of the game's TAA, at render scale
# The player put an upscaler library of their own beside the program.
f10-upscaler-own = Your own upscaler
f10-upscaler-own-about = The upscaler you installed, in place of the game's TAA
f10-upscaler-own-model = Your own upscaler picks its model: leave this on Auto
f10-render-scale = Render scale
f10-render-scale-about = Share of the output DLSS or FSR 4 draws; lower is faster
f10-scale-native = 100 % (native)
f10-scale-game = 67 % (the game's own)
f10-scale-100 = 100 %
# The names AMD gives its FSR quality modes.
f10-scale-77 = 77 % (Ultra quality)
f10-scale-67 = 67 % (Quality)
f10-scale-59 = 59 % (Balanced)
f10-scale-50 = 50 % (Performance)
f10-fsr4-model = FSR 4 model
f10-fsr4-model-about = Auto lets AMD pick the model that suits the graphics card
f10-dlss-model = DLSS preset
f10-dlss-model-about = As NVIDIA: K from 57 %, M at 50 %, L below; brief pause
f10-ray-reconstruction-about = Cleans ray-traced light. Auto: E, or F below 67 % scale
f10-max-ray-tracing-about = Raw reflections for Ray Reconstruction; that must stay on
f10-only-with-ray-reconstruction = Only with Ray Reconstruction
f10-upscaler-dlss-about = NVIDIA DLSS in place of the game's TAA; 100 % is DLAA
f10-frame-generation = Frame generation
f10-frame-generation-about = Frames shown per drawn one; the cap counts the drawn ones
f10-frame-maker = Frame maker
f10-frame-maker-about = DLSS: RTX 40 and 50. SM86, XeMFG: only if installed.
f10-reflex-boost = On + boost
f10-reflex-about = NVIDIA: less input delay; stays on with frame generation
f10-only-with-scale = Only with DLSS or FSR 4
f10-only-with-dlss = Only with DLSS
f10-auto = Auto
f10-auto-amd = Auto (AMD)
# The language of the game itself, not of this menu.
f10-language = Language
f10-language-about = Language of the game's texts and menus
f10-language-auto = Auto (Windows)
f10-subtitles = Subtitles
f10-subtitles-about = What the characters say, as text
f10-anti-lag-about = AMD only: less input lag when the graphics card is the limit
f10-first-person = First person view
f10-first-person-about = On: a key switches it, B unless you chose another
f10-speed-limiter = R2 speed limiter (DualSense)
f10-speed-limiter-about = R2 at the notch: the road's speed. Pulled through: full gas
f10-first-person-fov = First person field of view
f10-first-person-fov-about = How far to the sides you see on foot; scopes are unchanged
f10-third-person-fov = Third person field of view
f10-third-person-fov-about = On foot and in vehicles, from behind. Aiming still zooms
f10-fov-game = The game's own
f10-fov-degrees = { $degrees } degrees
f10-perf-overlay = Performance overlay
f10-perf-overlay-about = Compact adds frame time and 1% low; Full, load and memory
# room: 24
f10-perf-fps = FPS only
f10-perf-compact = Compact
f10-perf-full = Full
f10-text-size = Text size
f10-text-size-about = Size of the text in the settings menu
f10-size-small = Small
f10-size-medium = Medium
f10-size-large = Large
# Where the frame counter stands on the screen.
f10-counter-corner = Counter position
f10-counter-corner-about = The screen corner for the counter and its notices
# room: 24
f10-corner-top-left = Top left
# room: 24
f10-corner-top-right = Top right
# room: 24
f10-corner-bottom-left = Bottom left
# room: 24
f10-corner-bottom-right = Bottom right
f10-counter-size = Counter size
f10-counter-size-about = Size of the counter and its notices; follows screen height
f10-preset = All quality levels
f10-preset-about = Warning: changes here can cost many FPS or look wrong
# On for a card with 8 GB or less; it lowers two settings of the game that take much memory.
f10-low-memory = Low video memory
f10-low-memory-about = For 8 GB cards: coarser lamp shadows and mirrors save VRAM
f10-texture-detail = Texture detail
f10-texture-detail-about = How soon textures get softer with distance
# How far the grass is drawn; its lowest choice is the game's Xbox Series S number.
f10-grass-distance = Grass distance
f10-grass-distance-about = Where the grass ends
# The models of the ground and of what stands around the player.
f10-world-distances = Ground and surroundings
f10-world-distances-about = Where ground and surroundings turn into simpler models
# People in the streets, in percent of the game's own number.
# Traffic and parked vehicles; those already parked stay until the player comes to another place.
# The consoles whose settings the game ships: "as on that console".
f10-profile = Console profile
f10-profile-about = Low FPS or odd graphics? Go back to Xbox Series X

f10-effect-depth-of-field = Depth of field
f10-effect-depth-of-field-about = Blur of what is out of focus, also in cutscenes
f10-effect-vignette = Vignette
f10-effect-vignette-about = Darker corners all the time
f10-effect-dark-edges = Dark screen edges
f10-effect-dark-edges-about = A dark gradient along the edges, apart from the vignette
f10-effect-heat-haze = Heat haze
f10-effect-heat-haze-about = Air that shimmers over heat; fog and light stay
f10-effect-aim-vignette = Aim vignette
f10-effect-aim-vignette-about = Darker corners while aiming or moving fast

## F10: values of the game's graphics settings

f10-level-low = Low
f10-level-medium = Medium
f10-level-high = High
f10-level-ultra = Ultra
f10-value-reduced = Reduced
# Sizes of a picture the game draws into: full size, half, a quarter, an eighth.
f10-value-full = Full
f10-value-half = Half
# Between the game's own distance and that of Xbox Series S.
f10-value-between = In between
f10-value-quarter = Quarter
f10-value-eighth = Eighth
f10-value-normal = Normal
f10-value-double = Double

## F10: why a row of the game's settings is not an ordinary one

f10-state-unread = No effect found: nothing in the game reads it
f10-state-reset-only = No effect found: a change only causes a frame reset
# The trials were made in scenes where nothing moves.
f10-state-unseen = Not known to change anything you can see
f10-risk-may-crash = May crash the game
f10-risk-beyond = Its beyond values are outside the game's own menu range
f10-state-set-by-output = Set by Output resolution
f10-state-port-chooses = The port chooses it with its own display settings

## F10: which way a row costs speed or memory, after its line of help

f10-cost-gpu = Higher costs more GPU time
f10-cost-memory = Higher takes more video memory
f10-cost-both = Higher costs GPU time and video memory
f10-cost-processor = Lower gives the processor less to do
f10-cost-on-gpu = On costs GPU time
f10-cost-on-both = On costs GPU time and video memory
f10-cost-on-processor = On gives the processor less to do
f10-cost-fewer = Higher draws less and saves GPU time
f10-cost-lower-gpu = Lower costs more GPU time
f10-cost-full-memory = Full takes more video memory
f10-cost-full-gpu = Full costs the most GPU time
f10-cost-darker = Higher makes them darker
f10-cost-blur = Higher blurs more
f10-cost-draw-distance = Lower is faster and saves up to about 390 MB of video memory
f10-cost-sun = Ultra costs the most GPU time; Medium the least, not Low
f10-cost-strength = 0 turns it off; the others cost the same GPU time
f10-cost-upgrades = Higher: sharp sooner, but a frame can take longer
f10-cost-rt-structure = Low saves about 120 MB, but was slower in our trial
f10-cost-shading = On saves 0.1 to 0.6 ms a frame
f10-cost-triple = On takes 63 MB more at 4K; we saw no gain in speed
f10-cost-grass = Nearer saves GPU time: 0.1 to 0.2 ms with the next row
f10-cost-nearer = Nearer saves GPU time
f10-cost-texture-detail = 50 % saves about 245 MB of video memory

## F10: the game's graphics settings, each with its one line of help.
## Names of techniques (LOD, BVH, RT, TAA, MSAA, FSR) stay as they are.

f10-knob-ambient-lighting = Ambient lighting
f10-knob-ambient-lighting-about = Soft shade in corners and where things touch

f10-knob-sun-cascades = Sun shadows
f10-knob-sun-cascades-about = How sharp the shadows of the sun are

f10-knob-global-illumination = Global illumination
f10-knob-global-illumination-about = Light that bounces off things, and reflections

f10-knob-hair = Hair
f10-knob-hair-about = Strands of hair; seen with much hair up close

f10-knob-lighting = Lighting
f10-knob-lighting-about = Low turns some parts of the light off

f10-knob-local-light-maps = Local light shadows
f10-knob-local-light-maps-about = How sharp the shadows of lamps are

f10-knob-planar-reflections = Mirrors
f10-knob-planar-reflections-about = Quality of mirrors; seen only with a mirror in view

f10-knob-particles = Particles
f10-knob-particles-about = Smoke, sparks and fire

f10-knob-reflections = Reflections
f10-knob-reflections-about = Reflection maps: Low 128 px, High 256 px

f10-knob-taa = Temporal AA
f10-knob-taa-about = Smooths edges over several frames; Off leaves them jagged

f10-knob-tessellation = Tessellation
f10-knob-tessellation-about = Relief of rough ground and walls; seen up close

f10-knob-decals = Decals
f10-knob-decals-about = How far away new marks, such as bullet holes, appear

f10-knob-particle-lighting = Particle lighting
f10-knob-particle-lighting-about = How smoke, sparks and dust take the light

f10-knob-scattering-volume = Scattering volume
f10-knob-scattering-volume-about = Light scattering in the air

f10-knob-terrain = Terrain
f10-knob-terrain-about = Sharpness of the ground; seen when moving fast

f10-knob-terrain-sun-maps = Terrain shadows
f10-knob-terrain-sun-maps-about = Shadows the terrain casts

f10-knob-trees = Trees
f10-knob-trees-about = Trees in the wind and in reflections; seen in motion

f10-knob-imposters = Imposters
f10-knob-imposters-about = Sharpness of the flat pictures that stand for far things

f10-knob-volumetrics-lighting = Volumetrics lighting
f10-knob-volumetrics-lighting-about = How finely light falls through fog

f10-knob-volumetrics-raymarch = Volumetrics raymarch
f10-knob-volumetrics-raymarch-about = How smooth fog and beams of light look

f10-knob-water-lighting = Water lighting
f10-knob-water-lighting-about = How water is lit

f10-knob-water-reflections = Water reflections
f10-knob-water-reflections-about = Reflections on water

f10-knob-water-refraction = Water refraction
f10-knob-water-refraction-about = What shows through water

f10-knob-water-simulation = Water simulation
f10-knob-water-simulation-about = How finely water moves: waves and ripples

f10-knob-water-tessellation = Water tessellation
f10-knob-water-tessellation-about = How finely the surface of the water is shaped
f10-knob-water-tessellation-risk = Ultra is outside the game's own menu range

f10-knob-rt-structure = RT structure (BVH)
f10-knob-rt-structure-about = How finely ray tracing sees the world

f10-knob-rt-sun = RT sun quality
f10-knob-rt-sun-about = Above Low the shadows of the sun are ray traced

f10-knob-alpha-transmission = Light through foliage
f10-knob-alpha-transmission-about = Light through foliage; Low skips it on small things

f10-knob-hair-simulation = Hair simulation
f10-knob-hair-simulation-about = Movement of hair; seen only while it moves

f10-knob-texture-streaming = Texture streaming
f10-knob-texture-streaming-about = How much memory the game keeps for textures

f10-knob-grass-sun-occlusion = Grass shadows
f10-knob-grass-sun-occlusion-about = Shadows of grass; Low has none

f10-knob-draw-distance = Draw distance (LOD)
f10-knob-draw-distance-about = How far away things keep their full models

f10-knob-texture-distance = Texture distance
f10-knob-texture-distance-about = How far away textures stay sharp

f10-knob-small-cull = Small object cull
f10-knob-small-cull-about = Things smaller than this are not drawn; 0 draws all

f10-knob-texture-upgrades = Texture upgrades/frame
f10-knob-texture-upgrades-about = Only the speed: textures that get sharper in one frame

f10-knob-vehicle-detail-bias = Vehicle detail bias
f10-knob-vehicle-detail-bias-about = How soon vehicles turn into simpler models

f10-knob-screen-space-sun = Screen-space sun occl.
f10-knob-screen-space-sun-about = Contact shadows on people in the sun, 0 to 1

f10-knob-height-map-sun = Height-map sun occl.
f10-knob-height-map-sun-about = Shadows on far land; seen with a low sun, 0 to 1

f10-knob-tinted-alpha-occlusion = Tinted see-through occl.
f10-knob-tinted-alpha-occlusion-about = Coloured sun shadows through tinted glass

f10-knob-particle-occlusion = Particle sun occlusion
f10-knob-particle-occlusion-about = Smoke and dust cast shadows in the sun

f10-knob-variable-rate-shading = Variable rate shading
f10-knob-variable-rate-shading-about = Grass and some other things are drawn coarser
f10-knob-variable-rate-shading-risk = Grass gets grainier

f10-knob-skin-scattering = Light in skin
f10-knob-skin-scattering-about = Soft light under the skin; seen up close

f10-knob-damage-models = Damage models
f10-knob-damage-models-about = Models of damaged things; seen only on damage

f10-knob-decoration-size = Decoration target size
f10-knob-decoration-size-about = Sharpness of tattoos and blood on people; seen up close

f10-knob-deep-surface = Deep surfaces
f10-knob-deep-surface-about = Ground that gives way, such as sand and mud

f10-knob-hair-memory = Hair memory
f10-knob-hair-memory-about = Video memory kept for hair: about 47 to 126 MB

f10-knob-motion-blur = Motion blur
f10-knob-motion-blur-about = Blur of fast movement; none while nothing moves

f10-knob-motion-blur-limit = Motion blur limit
f10-knob-motion-blur-limit-about = The longest blur; needs Motion blur and movement

f10-knob-motion-blur-strength = Motion blur strength
f10-knob-motion-blur-strength-about = How strong the blur is; needs Motion blur and movement

f10-knob-surface-relief = Surface relief
f10-knob-surface-relief-about = Relief drawn into flat surfaces (parallax)

f10-knob-rt-local = RT lamp shadows
f10-knob-rt-local-about = Above Low the shadows of lamps are ray traced

f10-knob-rt-far-lights = RT far light shadows
f10-knob-rt-far-lights-about = Ray-traced shadows of far lamps; needs RT sun above Low

f10-knob-see-through-shadows = See-through shadow size
f10-knob-see-through-shadows-about = Sharpness of the shadows of glass and cloth

f10-knob-soft-shadows = Soft shadows
f10-knob-soft-shadows-about = How soft the edges of the sun's shadows are

f10-knob-sharpening = Sharpening
f10-knob-sharpening-about = The game's own; runs only with Temporal AA, no upscaler

f10-knob-reflection-samples = Reflection samples
f10-knob-reflection-samples-about = Samples of the screen-space reflections

f10-knob-vehicle-textures = Vehicle textures
f10-knob-vehicle-textures-about = Largest texture size of vehicles

f10-knob-hd-vehicles = Vehicles in full detail
f10-knob-hd-vehicles-about = Vehicles close to you in full detail

f10-knob-fog-full-size = Fog at half resolution
f10-knob-fog-full-size-about = Fog drawn at 1/2 of the picture's size; Off: 3/8

f10-knob-water-reflection-width = Water reflection width
f10-knob-water-reflection-width-about = Width of the water reflection target, in pixels

f10-knob-water-reflection-height = Water reflection height
f10-knob-water-reflection-height-about = Height of the water reflection target, in pixels

f10-knob-water-screen-reflections = Water screen reflections
f10-knob-water-screen-reflections-about = Screen-space reflections on water

f10-knob-water-waves = Water surface waves
f10-knob-water-waves-about = How fine the waves on the water are

f10-knob-weapon-textures = Weapon textures
f10-knob-weapon-textures-about = Largest texture size of weapons

f10-knob-time-cycle = Time of day quality
f10-knob-time-cycle-about = A level of the light and weather over the day

f10-knob-mip-bias = Texture sharpness bias
f10-knob-mip-bias-about = Below 0 textures are sharper and shimmer more

f10-knob-texture-distance-near = Texture dist., fine mats
f10-knob-texture-distance-near-about = Texture distance of materials marked high

f10-knob-texture-distance-medium = Texture dist., mid mats
f10-knob-texture-distance-medium-about = Texture distance of materials marked medium

f10-knob-texture-distance-low = Texture dist., plain mats
f10-knob-texture-distance-low-about = Texture distance of materials marked low

f10-knob-texture-distance-buildings = Texture dist., buildings
f10-knob-texture-distance-buildings-about = Texture distance of buildings

f10-knob-texture-distance-objects = Texture dist., objects
f10-knob-texture-distance-objects-about = Texture distance of objects

f10-knob-texture-distance-hd = Texture dist., HD models
f10-knob-texture-distance-hd-about = Texture distance of full-detail models

f10-knob-texture-distance-orphan-hd = Texture dist., lone HD
f10-knob-texture-distance-orphan-hd-about = Texture distance of HD models without far models

f10-knob-texture-distance-lod = Texture dist., far models
f10-knob-texture-distance-lod-about = Texture distance of far (LOD) models

f10-knob-texture-distance-slod1 = Texture dist., far 1
f10-knob-texture-distance-slod1-about = Texture distance of farther models, step 1

f10-knob-texture-distance-slod2 = Texture dist., far 2
f10-knob-texture-distance-slod2-about = Texture distance of farther models, step 2

f10-knob-texture-distance-slod3 = Texture dist., far 3
f10-knob-texture-distance-slod3-about = Texture distance of farther models, step 3

f10-knob-texture-distance-slod4 = Texture dist., far 4
f10-knob-texture-distance-slod4-about = Texture distance of farther models, step 4

f10-knob-lens-flare-size = Lens flare size
f10-knob-lens-flare-size-about = Size the lens flares are drawn at

f10-knob-triple-buffering = Triple buffering
f10-knob-triple-buffering-about = The game takes 3 pictures in turn instead of 2

f10-knob-fullscreen-size = Fullscreen resolution
f10-knob-fullscreen-size-about = Size of the picture

f10-knob-frame-rate-limit = Frame rate limit
f10-knob-frame-rate-limit-about = Most frames per second
f10-knob-frame-rate-limit-state = Set by Frame cap

f10-knob-vertical-sync = V-sync
f10-knob-vertical-sync-about = Wait for the screen
f10-knob-vertical-sync-state = Set by Present

f10-knob-ui-overlay = Separate interface picture
f10-knob-ui-overlay-about = The interface drawn at its own size

f10-knob-ui-size = Interface resolution
f10-knob-ui-size-about = Size the interface is drawn at

f10-knob-windowed = Windowed
f10-knob-windowed-about = Window or full screen
f10-knob-windowed-state = Always a window, of the size of Output resolution

f10-knob-windowed-size = Window resolution
f10-knob-windowed-size-about = Size of the window

f10-knob-ai-behaviour = AI behaviour
f10-knob-ai-behaviour-about = Behaviour of the characters

f10-knob-ai-components = AI components
f10-knob-ai-components-about = Parts of the characters' minds

f10-knob-ai-motion = AI motion
f10-knob-ai-motion-about = How near people must be to move in full detail

f10-knob-ai-time-slices = AI update rate
f10-knob-ai-time-slices-about = How often new people think: 10 to 25 times a second

f10-knob-audio-voices = Voice budget
f10-knob-audio-voices-about = How many sounds play at once

f10-knob-audio-ambisonics = Surround ambience budget
f10-knob-audio-ambisonics-about = How much of the sound around you plays at once

f10-knob-audio-groups = Sound environment groups
f10-knob-audio-groups-about = How many sounds can have the echo of their own place

f10-knob-audio-metrics = Sound environment detail
f10-knob-audio-metrics-about = How finely the echo of a place is worked out

f10-knob-audio-slow-updates = Fewer sound updates
f10-knob-audio-slow-updates-about = Sounds follow what makes them less often

f10-knob-physics = Physics
f10-knob-physics-about = Low and Medium are simpler; the picture does not change
f10-knob-physics-risk = Below High things can move differently

f10-knob-anisotropic-filtering = Anisotropic filtering
f10-knob-anisotropic-filtering-about = Sharpness of roads and walls seen at an angle

f10-knob-fsr-sharpening = FSR 4 sharpening
f10-knob-fsr-sharpening-about = Sharpening that FSR 4 adds to its picture; 1 is strongest

f10-knob-fur = Fur
f10-knob-fur-about = How full fur looks

f10-knob-people-textures = People textures
f10-knob-people-textures-about = Largest texture size of people

f10-knob-people-prop-textures = People's item textures
f10-knob-people-prop-textures-about = Sharpness of what people wear and carry

f10-knob-rt-moving-things = RT moving shadows
f10-knob-rt-moving-things-about = Moving things in RT lamp shadows, at night; RT stays on

f10-knob-long-shadows = Long shadows
f10-knob-long-shadows-about = Shadows that reach farther

f10-knob-sharpening-strength = Sharpening strength
f10-knob-sharpening-strength-about = How strong the game's own sharpening is, 0 to 1

f10-knob-map-smoothing = Map edge smoothing
f10-knob-map-smoothing-about = Edge smoothing (MSAA) of the map

f10-knob-graphics-card = Graphics card
f10-knob-graphics-card-about = The card the game draws with

f10-knob-monitor = Monitor
f10-knob-monitor-about = The monitor the game shows on

## Over the game: the frame counter and the short notices beside it. Very little room: a few words.

# After a number, with Frame Generation on: the frames a second the game draws itself.
# room: 13
hud-real = real FPS
# After a number, with Frame Generation on: the frames a second on the screen, generated ones included.
# room: 13
hud-displayed = displayed
# After a number of frames a second: the rate over the slowest hundredth of the frames.
# room: 10
hud-low = 1% low
# A notice while shaders are made ready; a count follows.
# room: 30
hud-compiling = Compiling shaders
# $count is how many shaders are still to compile, such as 1,284.
hud-left = { $count } left
# A notice while the game waits for a few pipelines; a count follows.
# room: 30
hud-pipelines = Compiling pipelines
# room: 30
hud-ready = Shaders ready
# The game shows no picture for a while; the seconds follow.
# room: 20
hud-loading = Loading
# A frame log (a file of frame times, for testers) is being recorded; the time follows.
# room: 30
hud-recording = Recording frames
# The file's name follows.
# room: 34
hud-saved = Frame log saved
hud-not-saved = Frame log not written: the log says why
# An achievement of the game was just unlocked; its name follows.
# room: 30
hud-unlocked = Achievement unlocked
# The loaded save already has these: they were done before this program kept them.
# room: 60
hud-found = { $count ->
    [one] { $count } achievement found in your save
   *[other] { $count } achievements found in your save
}

## F10: the page of the achievements

# room: 34
f10-achievements-show = Show hidden achievements
f10-achievements-show-about = Also the names of the hidden ones that are not unlocked yet, and what to do for them
f10-achievements-show-ask = They tell parts of the story before you play them. Press again to show them
# room: 34
f10-achievements-cover = Cover the hidden achievements
f10-achievements-cover-about = Covers again the names of those that are not unlocked yet, and what to do for them
# room: 60
f10-achievements-count = { $unlocked } of { $all } unlocked · { $score } of { $most } G
# room: 70
f10-achievements-not-kept = Achievements are not kept now: the log says why
# room: 30
f10-achievement-unlocked = Unlocked on { $day }
# room: 30
f10-achievement-found = In your save on { $day }
# room: 20
f10-achievement-locked = Locked

## The achievements' grades, and what stands in the place of a hidden one until it is unlocked

# room: 14
achievement-grade-platinum = Platinum
# room: 14
achievement-grade-gold = Gold
# room: 14
achievement-grade-silver = Silver
# room: 14
achievement-grade-bronze = Bronze
# room: 46
achievement-hidden = Hidden achievement
# room: 80
achievement-hidden-about = Shown once it is unlocked

## The game's achievements: a name, and what to do for it. The names are the game's own ones in each language: they are not translated, they are looked up. What to do is said in our own words.

# room: 46
achievement-1000 = Vice Got a Price!
# room: 80
achievement-1000-about = Unlock all the others
# room: 46
achievement-1 = Just Like Paradise
# room: 80
achievement-1-about = Finish the mission Gone Fishing
# room: 46
achievement-2 = Paradise Lost
# room: 80
achievement-2-about = Finish chapter 1 of the story
# room: 46
achievement-3 = T**s Ass Drug Money
# room: 80
achievement-3-about = Finish chapter 2 of the story
# room: 46
achievement-4 = Vice City, Baby!
# room: 80
achievement-4-about = Finish chapter 3 of the story
# room: 46
achievement-5 = Top Of The World, Ma
# room: 80
achievement-5-about = Finish chapter 4 of the story
# room: 46
achievement-6 = You Gotta Know When to Get Off
# room: 80
achievement-6-about = Finish the last mission of the story
# room: 46
achievement-7 = Trust
# room: 80
achievement-7-about = Finish the mission Breakfast Run
# room: 46
achievement-8 = Break the Bank
# room: 80
achievement-8-about = Finish the mission The Cartel Heist
# room: 46
achievement-9 = Family Matters
# room: 80
achievement-9-about = Finish the mission Child's Play
# room: 46
achievement-10 = DWNFALL
# room: 80
achievement-10-about = Finish the mission Headliners
# room: 46
achievement-11 = Hi-Jacked
# room: 80
achievement-11-about = Finish the mission VCIA Takedown
# room: 46
achievement-12 = Snow Storm
# room: 80
achievement-12-about = Finish the mission Operation Savage Glory
# room: 46
achievement-13 = A Long Road
# room: 80
achievement-13-about = Reach 100% completion
# room: 46
achievement-14 = Cunning Stunts
# room: 80
achievement-14-about = Complete 250 stunts
# room: 46
achievement-15 = Master of None
# room: 80
achievement-15-about = Try all 9 kinds of activity
# room: 46
achievement-16 = The Shootist
# room: 80
achievement-16-about = Earn 42 gold medals at shooting ranges
# room: 46
achievement-17 = Top Fun
# room: 80
achievement-17-about = Win a drone race at each of 14 locations
# room: 46
achievement-18 = Earn Cash, Not Kudos
# room: 80
achievement-18-about = Win 20 different races
# room: 46
achievement-19 = Baited My Tackle
# room: 80
achievement-19-about = Beat Cal in a fishing challenge
# room: 46
achievement-20 = Stick Fiddler
# room: 80
achievement-20-about = Finish one of the arcade games
# room: 46
achievement-21 = Road to Rehabilitation
# room: 80
achievement-21-about = Finish Andy's last mission
# room: 46
achievement-22 = This Was No Boat Accident
# room: 80
achievement-22-about = Finish Kenton's last mission
# room: 46
achievement-23 = The Lone Rider
# room: 80
achievement-23-about = Finish Billy's last mission
# room: 46
achievement-24 = Strangers & Freaks
# room: 80
achievement-24-about = Finish 8 strands of Strangers & Freaks
# room: 46
achievement-25 = Supply & Demand
# room: 80
achievement-25-about = Finish Randy's last mission
# room: 46
achievement-26 = Spin On This!
# room: 80
achievement-26-about = Finish Tyrone's last mission
# room: 46
achievement-27 = Positive Mental Attitude
# room: 80
achievement-27-about = Meditate at every meditation spot
# room: 46
achievement-28 = Fair Game
# room: 80
achievement-28-about = Hunt a unique animal for Bret
# room: 46
achievement-29 = Don't Touch My Deck
# room: 80
achievement-29-about = Complete 3 sets of trading cards
# room: 46
achievement-30 = You WAiNKer!
# room: 80
achievement-30-about = Use WAiNK at 100 locations
# room: 46
achievement-31 = One Last Thing
# room: 80
achievement-31-about = Complete 50 challenges
# room: 46
achievement-32 = Hot Together
# room: 80
achievement-32-about = Lose a 4-star wanted level with your partner
# room: 46
achievement-33 = Retail Therapy
# room: 80
achievement-33-about = Rob 3 stores in a row while wanted, with your partner
# room: 46
achievement-34 = Whip It Good
# room: 80
achievement-34-about = Scan 100 vehicles with WAiNK
# room: 46
achievement-35 = Gunslinger
# room: 80
achievement-35-about = Take down 5 enemies in one Combat Focus
# room: 46
achievement-36 = Catch Me If You Can
# room: 80
achievement-36-about = Take off in an airliner stolen from the airport
# room: 46
achievement-37 = Challenging Tank
# room: 80
achievement-37-about = Take down enemies from a stolen tank
# room: 46
achievement-38 = Sneakthief
# room: 80
achievement-38-about = Rob a jewelry store without being noticed
# room: 46
achievement-39 = Maximum Withdrawal
# room: 80
achievement-39-about = Rob 5 bank vaults and get away
# room: 46
achievement-40 = A Classic Blitz Play
# room: 80
achievement-40-about = Rob an armored truck and get away
# room: 46
achievement-41 = The Goodtime State
# room: 80
achievement-41-about = Explore all of Leonida
# room: 46
achievement-42 = Pest Control
# room: 80
achievement-42-about = Rob an operation of each of the 9 gangs
# room: 46
achievement-43 = In The Beginning…
# room: 80
achievement-43-about = Have a cocktail at Ocean Beach
# room: 46
achievement-44 = Capital Offense
# room: 80
achievement-44-about = Drive the blue Banshee out through a showroom window
# room: 46
achievement-45 = Let's Go Bowling
# room: 80
achievement-45-about = Rob Kingpin Bowling and get away
# room: 46
achievement-46 = Personal Best
# room: 80
achievement-46-about = Max out Strength with both Jason and Lucia
# room: 46
achievement-47 = Actions Speak Louder
# room: 80
achievement-47-about = Do 500 things that shape your Criminal Profile
# room: 46
achievement-48 = Bad Luck, I Guess
# room: 80
achievement-48-about = Redo the robbery of the prologue as Lucia alone, and flee on foot
# room: 46
achievement-49 = The Truth Is Out There
# room: 80
achievement-49-about = See what appears in the countryside at night
# room: 46
achievement-50 = Ten Pin
# room: 80
achievement-50-about = Kick 10 pedestrians from a motorbike in 60 seconds
# room: 46
achievement-51 = Dime on the Dollar
# room: 80
achievement-51-about = Launder $250,000
# room: 46
achievement-52 = Treat Yo Self
# room: 80
achievement-52-about = Spend $100,000 in shops
# room: 46
achievement-53 = Little Boxes
# room: 80
achievement-53-about = Own all 8 garages
# room: 46
achievement-54 = On the Spot
# room: 80
achievement-54-about = Register 10 vehicles with Scooter Bros.

## The launcher: the converted game files packed again

# The title of the page while it works.
# room: 34
launcher-repack-title = Improving the game files
# Under it: the files are those the program has converted for this PC.
launcher-repack-intro = The converted game files are put in a newer form, which can make the game stutter less.
# Over the bar: the main work, the check after a run that was cut off (power, crash), the end.
# room: 60
launcher-repack-work = Converting to the newer form
# room: 60
launcher-repack-checking = Checking the files: the last run was cut off
# room: 60
launcher-repack-reclaiming = Freeing disk space
# Under the bar before there is something to count.
launcher-repack-getting-ready = Getting ready
# Under the bar.
launcher-repack-done = { $done } of { $total } GB
# At the right of the title. "min" is minutes.
# room: 32
launcher-repack-time-left = About { $minutes } min left
# In its place until the speed is known. room: 32
launcher-repack-time-soon = Working out the time left
# The button beside the intro. room: 28
launcher-why-button = Why does it take so long?
# Over the answer.
launcher-why-title = Why this takes so long
# The answer, in two parts: three lines of a small window for the first, two for the second.
# "The processor" is the PC's; 257 GB is the size of everything unpacked.
launcher-repack-why-work = The textures and world data, already converted, are packed again in a form the processor opens faster while you play. All of it, up to about 257 GB, is unpacked, packed again and checked piece by piece.
# "Above": the buttons for the processor use stand over this text.
launcher-repack-why-once = It happens only once. You can stop, play and go on later. Other programs slow it down; with more processor use, set above, it is faster.
# Beside the Stop button.
launcher-repack-keeps = You can stop at any time. What is done is kept, and you can play before the rest is done.
# On the Play page, over the button of the next text.
launcher-repack-offer = The converted game files can be put in a newer form, which can make the game stutter less. It takes about { $minutes } min.
# room: 18
launcher-repack-button = Improve files
# After a press of that button: what it costs, over a button that starts it and one that goes back.
launcher-repack-confirm = It needs about { $needed } GB of free space, and the files grow by about { $grows } GB. You can stop at any time and play before it is done.
# room: 18
launcher-repack-start = Start
# In place of the offer when the drive is too full. $needed and $free are whole GB.
launcher-repack-short = The converted game files can be put in a newer form, but that needs about { $needed } GB of free space. Their drive has { $free } GB.
# When it is done.
launcher-repack-finished = The game files are in the newer form.
# When the player stopped it.
launcher-repack-stopped = What is done is kept, and you can play. The button below goes on with the rest.

## The launcher: why "Low video memory" is on or off

# The first start turned it on; $size is the graphics card's own memory.
launcher-low-memory-on = On: this card has { $size } GB.
launcher-low-memory-off = Off: this card has { $size } GB.
# The player turned it on for a card with more memory.
launcher-low-memory-large = This card has { $size } GB. With more than 8 GB it is off at the first start.
# The player turned it off, or the graphics are built into the processor.
launcher-low-memory-small = This card has { $size } GB. With 8 GB or less it is on at the first start, unless the graphics are built into the processor.
# Nobody has decided yet.
launcher-low-memory-open = The next start of the game turns it on for a card with 8 GB or less. This card has { $size } GB.
launcher-low-memory-unknown = The memory of the graphics card could not be read.
