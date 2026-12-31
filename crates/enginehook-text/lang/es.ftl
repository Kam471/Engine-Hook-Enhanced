### EngineHook: Español (es). The source of every text is en.ftl; docs/translating.md says how
### this file is written, checked and tried. Not checked by a native speaker yet.

## Words used in many places

common-on = Activado
common-off = Desactivado
common-default = Predeterminado
common-custom = Personalizado

## The interface language (this setting)

f10-interface-language = Idioma del menú
f10-interface-language-about = Idioma de este menú

## F10: head, pages and the keys at the bottom

f10-tab-graphics = Gráficos
f10-tab-advanced = Avanzado
f10-tab-display = Pantalla
f10-tab-overlay = Overlay
f10-tab-game = Juego
f10-tab-achievements = Logros
f10-close = Cerrar
f10-warning = Experimental: estos ajustes pueden cerrar el juego, estropear la imagen o ralentizarlo. Cambia uno cada vez.
f10-experimental = Experimental: solo se ha probado el perfil { $preset }
f10-experimental-now =
    { $count ->
        [0] Ahora: como el probado
        [one] Ahora: { $count } ajuste distinto
       *[other] Ahora: { $count } ajustes distintos
    }
f10-tried-tested = Probado
f10-tried-experimental = Experimental
f10-tried-as = Como { $preset }
f10-note-game = Estos ajustes prevalecen sobre lo que recuerda una partida guardada

f10-key-up-down = Arriba Abajo
f10-key-left-right = Izquierda Derecha
f10-key-enter = Intro
f10-key-del = Supr
f10-key-tab = Tab
f10-key-shift-up-down = Mayús + Arriba Abajo
f10-key-esc = Esc
f10-does-choose = elegir
f10-does-change = cambiar
f10-does-default = por defecto
f10-does-next-page = sig. página
f10-does-next-group = sig. grupo
f10-does-close = cerrar
f10-pad-dpad = Cruceta
f10-pad-a = A, Cruz
f10-pad-x = X, Cuadrado
f10-pad-shoulders = LB RB, L1 R1
f10-pad-triggers = LT RT, L2 R2
f10-pad-b = B, Círculo
f10-does-choose-change = elegir, cambiar
f10-does-press = pulsar
f10-does-page = página
f10-does-group = grupo
f10-saved-on-closing = Guarda al cerrar

## F10: what a row shows

f10-mark-now = Al instante
f10-mark-pause = Pausa breve
f10-mark-next-start = Próximo inicio
f10-mark-not-used = Aún sin uso
f10-mark-locked = Bloqueado
f10-mark-no-effect = Sin efecto
f10-mark-not-available = No disponible
f10-mark-part-pause = En parte tras una pausa breve
f10-mark-part-next-start = En parte en el próximo inicio
f10-reset = Reiniciar
f10-show = Mostrar
f10-hide = Ocultar
f10-default-is = Predeterminado: { $value }
f10-now-is = Ahora: { $value }
f10-go-to = Ir a { $setting }
f10-risk-is = Riesgo: { $risk }
f10-in-game-code = En el código del juego: { $section }
f10-section-video = Vídeo
f10-section-graphics = Gráficos
f10-section-advanced-graphics = Gráficos avanzados
f10-value-another = otro valor
f10-value-not-read = aún no leído
f10-value-with-note = { $value } ({ $note })
f10-note-default = por defecto
f10-note-beyond = más allá
f10-note-none = ninguno

f10-applies-now = Se aplica al instante
f10-applies-part-pause = Se aplica al instante, una parte tras una pausa breve
f10-applies-part-next-start = Se aplica al instante, una parte en el próximo inicio del juego
f10-applies-pause = Se aplica tras una pausa breve: el juego vuelve a preparar sus gráficos
f10-applies-next-start = Se aplica en el próximo inicio del juego
f10-applies-not-used = Guardado, pero esta versión aún no lo usa

f10-only-with-fsr4 = Solo con el upscaler FSR 4
f10-only-with-taa = Solo con AA temporal y sin upscaler
f10-only-with-first-person = Solo con la vista en primera persona activada
f10-no-shading-rate = Esta tarjeta gráfica no tiene variable rate shading
f10-no-fsr4 = FSR 4 no está disponible en esta tarjeta
f10-own-refused = Tu propio upscaler no se inició, mira el registro

## F10: buttons that are no setting

f10-give-back = Restablecer todos los ajustes gráficos
f10-give-back-about = Cada ajuste gráfico vuelve a su valor predeterminado, también los avanzados
f10-reset-advanced = Restablecer los ajustes avanzados
f10-reset-advanced-about = Los ajustes de esta página vuelven a sus valores predeterminados
f10-unsupported = Sin efecto o en duda
f10-unsupported-about = Lo que el juego no lee, lo que está en duda y lo que decide otra fila
f10-unsupported-count = Sin efecto o en duda ({ $count })
f10-unsupported-short = Sin efecto
f10-window-mode = Modo de ventana
f10-window-mode-about = En ventana, o sin bordes en toda la pantalla, hasta que salgas
f10-to-full-screen = Cambiar a pantalla completa
f10-to-window = Cambiar a ventana
f10-press-again = Pulsa otra vez para hacerlo
f10-profile-note = La resolución y el límite de fotogramas se quedan como están
f10-preset-note = Experimental: los niveles de ambas páginas

## F10: the line at the bottom when something went wrong

f10-status-file-unused = { $file }: { $error } (se usan los valores predeterminados)
f10-status-line-unused = { $file }: { $error } (línea sin uso)
f10-status-not-saved = no guardado: { $error }
f10-status-not-applied = No aplicado: { $why } ({ $name })
f10-status-graphics-refused = ajustes gráficos no aplicados: { $name }
f10-status-hdr-changed = El HDR de la pantalla cambió: el juego lo seguirá en el próximo inicio
f10-scaling = Render { $render } -> Salida { $output } ({ $how })
f10-scaling-native = nativa
f10-scaling-by = { $name }, { $percent } %
f10-scaling-by-active = { $name }, { $percent } %; activo { $active }
f10-scaling-own = tu propio upscaler

## F10: the headings of the graphics settings

f10-group-audio = Audio
f10-group-distances = Distancias y texturas
f10-group-light = Luz y sombras
f10-group-water = Agua y reflejos
f10-group-people = Gente y cámara
f10-group-behaviour = IA y física
f10-group-system = Tarjeta y pantalla
f10-group-screen-effects = Efectos de pantalla

## F10: the port's own settings

f10-fps-cap = Límite de fotogramas
f10-fps-cap-about = Máximo de fotogramas por segundo; Auto sigue al monitor
f10-fps-uncapped = Sin límite
f10-present = Presentación
f10-present-about = Sin V-sync: retraso mínimo; tearing en un monitor sin VRR
f10-present-without-vsync = Sin V-sync (VRR)
f10-present-vsync = V-sync
f10-output = Resolución de salida
f10-output-about = Tamaño de la imagen que ves; 5120 x 2880 necesita un upscaler
f10-upscaler = Upscaler
f10-upscaler-native = Desactivado (nativa)
f10-upscaler-native-about = Sin upscaling, hasta 3840 x 2160: se renderiza a la resolución de salida
f10-upscaler-rockstar = Rockstar (el del juego)
f10-upscaler-rockstar-about = El upscaler TAA del juego: escena a 2/3, TAA hasta la salida
f10-upscaler-fsr4-about = AMD FSR 4 en lugar del TAA del juego, a la escala de renderizado
f10-upscaler-own = Tu propio upscaler
f10-upscaler-own-about = El upscaler que instalaste, en lugar del TAA del juego
f10-upscaler-own-model = Tu propio upscaler elige su modelo: déjalo en Auto
f10-render-scale = Escala de renderizado
f10-render-scale-about = Parte de la resolución de salida que renderiza FSR 4; más baja es más rápida
f10-scale-native = 100 % (nativa)
f10-scale-game = 67 % (la del juego)
f10-scale-100 = 100 %
f10-scale-77 = 77 % (Ultracalidad)
f10-scale-67 = 67 % (Calidad)
f10-scale-59 = 59 % (Equilibrado)
f10-scale-50 = 50 % (Rendimiento)
f10-fsr4-model = Modelo de FSR 4
f10-fsr4-model-about = Auto deja que AMD elija el modelo adecuado para la tarjeta gráfica
f10-auto = Auto
f10-auto-amd = Auto (AMD)
f10-language = Idioma
f10-language-about = Idioma de los textos y menús del juego
f10-language-auto = Auto (Windows)
f10-subtitles = Subtítulos
f10-subtitles-about = Lo que dicen los personajes, como texto
f10-anti-lag-about = Solo AMD: menos retraso de entrada cuando el límite es la tarjeta gráfica
f10-first-person = Vista en primera persona
f10-first-person-about = Activado: una tecla la cambia, B si no elegiste otra
f10-first-person-fov = Campo de visión en primera persona
f10-first-person-fov-about = Cuánto ves hacia los lados a pie; las miras no cambian
f10-fov-game = El del juego
f10-fov-degrees = { $degrees } grados
f10-perf-overlay = Overlay de rendimiento
f10-perf-overlay-about = Compacto añade tiempo de fotograma y 1% low; Completo, carga y memoria
f10-perf-fps = Solo FPS
f10-perf-compact = Compacto
f10-perf-full = Completo
f10-text-size = Tamaño del texto
f10-text-size-about = Tamaño del texto del menú
f10-size-small = Pequeño
f10-size-medium = Mediano
f10-size-large = Grande
f10-counter-corner = Posición del contador
f10-counter-corner-about = La esquina de la pantalla para el contador y sus avisos
f10-corner-top-left = Arriba a la izquierda
f10-corner-top-right = Arriba a la derecha
f10-corner-bottom-left = Abajo a la izquierda
f10-corner-bottom-right = Abajo a la derecha
f10-counter-size = Tamaño del contador
f10-counter-size-about = Tamaño del contador y de sus avisos; sigue la altura de la pantalla
f10-preset = Todos los niveles de calidad
f10-preset-about = Experimental: los niveles principales de ambas páginas
f10-profile = Perfil de consola
f10-profile-about = Gráficos como en esa consola; resolución y límite de fotogramas se quedan
f10-low-memory = Poca memoria de vídeo
f10-low-memory-about = Para tarjetas de 8 GB: sombras de farolas y espejos más toscos, menos VRAM
f10-texture-detail = Detalle de las texturas
f10-texture-detail-about = Cuán pronto se suavizan las texturas con la distancia
f10-grass-distance = Distancia de la hierba
f10-grass-distance-about = Dónde termina la hierba
f10-world-distances = Terreno y entorno
f10-world-distances-about = Dónde pasan el suelo y el entorno a modelos más simples

f10-effect-depth-of-field = Profundidad de campo
f10-effect-depth-of-field-about = Desenfoque de lo que está fuera de foco, también en las cinemáticas
f10-effect-vignette = Viñeta
f10-effect-vignette-about = Esquinas más oscuras todo el tiempo
f10-effect-dark-edges = Bordes de pantalla oscuros
f10-effect-dark-edges-about = Un degradado oscuro a lo largo de los bordes, aparte de la viñeta
f10-effect-heat-haze = Calima
f10-effect-heat-haze-about = El aire que tiembla sobre el calor; la niebla y la luz se quedan
f10-effect-aim-vignette = Viñeta al apuntar
f10-effect-aim-vignette-about = Esquinas más oscuras al apuntar o al moverte rápido

## F10: values of the game's graphics settings

f10-level-low = Bajo
f10-level-medium = Medio
f10-level-high = Alto
f10-level-ultra = Ultra
f10-value-reduced = Reducido
f10-value-full = Completo
f10-value-half = Mitad
f10-value-between = Intermedio
f10-value-quarter = Un cuarto
f10-value-eighth = Un octavo
f10-value-normal = Normal
f10-value-double = Doble

## F10: why a row of the game's settings is not an ordinary one

f10-state-unread = Sin efecto conocido: nada en el juego lo lee
f10-state-reset-only = Sin efecto conocido: un cambio solo provoca un reinicio de fotogramas
f10-state-unseen = No se conoce ningún efecto visible
f10-risk-may-crash = Puede cerrar el juego de golpe
f10-risk-beyond = Sus valores «más allá» quedan fuera del rango del menú del juego
f10-state-set-by-output = Lo fija Resolución de salida
f10-state-port-chooses = Lo elige el port con sus propios ajustes de pantalla

f10-cost-gpu = Más alto cuesta más tiempo de GPU
f10-cost-memory = Más alto ocupa más memoria de vídeo
f10-cost-both = Más alto cuesta tiempo de GPU y memoria de vídeo
f10-cost-processor = Más bajo da menos trabajo al procesador
f10-cost-on-gpu = Activado cuesta tiempo de GPU
f10-cost-on-both = Activado cuesta tiempo de GPU y memoria de vídeo
f10-cost-on-processor = Activado da menos trabajo al procesador
f10-cost-fewer = Más alto dibuja menos y ahorra tiempo de GPU
f10-cost-lower-gpu = Más bajo cuesta más tiempo de GPU
f10-cost-full-memory = Completo ocupa más memoria de vídeo
f10-cost-full-gpu = Completo es lo que más tiempo de GPU cuesta
f10-cost-darker = Más alto las hace más oscuras
f10-cost-blur = Más alto desenfoca más
f10-cost-draw-distance = Más bajo es más rápido y ahorra hasta unos 390 MB de vídeo
f10-cost-sun = Ultra es lo que más cuesta; Medio lo que menos, no Bajo
f10-cost-strength = 0 la apaga; los demás cuestan el mismo tiempo de GPU
f10-cost-upgrades = Más alto: nítidas antes, pero un fotograma puede tardar más
f10-cost-rt-structure = Bajo ahorra unos 120 MB, pero fue más lento en nuestra prueba
f10-cost-shading = Activado ahorra de 0,1 a 0,6 ms por fotograma
f10-cost-triple = Activado ocupa 63 MB más en 4K; no vimos ganancia
f10-cost-grass = Más cerca ahorra GPU: de 0,1 a 0,2 ms con la fila siguiente
f10-cost-nearer = Más cerca ahorra tiempo de GPU
f10-cost-texture-detail = 50 % ahorra unos 245 MB de memoria de vídeo

## Names of techniques (LOD, BVH, RT, TAA, MSAA, FSR) stay as they are.

f10-knob-ambient-lighting = Iluminación ambiental
f10-knob-ambient-lighting-about = Sombra suave en los rincones y donde las cosas se tocan

f10-knob-sun-cascades = Sombras del sol
f10-knob-sun-cascades-about = Nitidez de las sombras del sol

f10-knob-global-illumination = Iluminación global
f10-knob-global-illumination-about = Luz que rebota en las cosas, y reflejos

f10-knob-hair = Pelo
f10-knob-hair-about = Mechones de pelo; se nota con mucho pelo de cerca

f10-knob-lighting = Iluminación
f10-knob-lighting-about = Bajo apaga algunas partes de la luz

f10-knob-local-light-maps = Sombras de luces locales
f10-knob-local-light-maps-about = Nitidez de las sombras de las lámparas

f10-knob-planar-reflections = Espejos
f10-knob-planar-reflections-about = Calidad de los espejos; solo se nota con un espejo a la vista

f10-knob-particles = Partículas
f10-knob-particles-about = Humo, chispas y fuego

f10-knob-reflections = Reflejos
f10-knob-reflections-about = Mapas de reflejos: Bajo 128 px, Alto 256 px

f10-knob-taa = AA temporal
f10-knob-taa-about = Suaviza los bordes; Desactivado los deja dentados

f10-knob-tessellation = Teselación
f10-knob-tessellation-about = Relieve de suelos y muros irregulares; se nota de cerca

f10-knob-decals = Calcomanías
f10-knob-decals-about = A qué distancia aparecen marcas nuevas, como agujeros de bala

f10-knob-particle-lighting = Iluminación de partículas
f10-knob-particle-lighting-about = Cómo recibe la luz el humo, las chispas y el polvo

f10-knob-scattering-volume = Volumen de dispersión
f10-knob-scattering-volume-about = Dispersión de la luz en el aire

f10-knob-terrain = Terreno
f10-knob-terrain-about = Nitidez del suelo; se nota al moverse rápido

f10-knob-terrain-sun-maps = Sombras del terreno
f10-knob-terrain-sun-maps-about = Sombras que proyecta el terreno

f10-knob-trees = Árboles
f10-knob-trees-about = Árboles al viento y en los reflejos; se nota en movimiento

f10-knob-imposters = Impostores
f10-knob-imposters-about = Nitidez de las imágenes planas de las cosas lejanas

f10-knob-volumetrics-lighting = Iluminación volumétrica
f10-knob-volumetrics-lighting-about = Finura de la luz que cruza la niebla

f10-knob-volumetrics-raymarch = Raymarch volumétrico
f10-knob-volumetrics-raymarch-about = Suavidad de la niebla y los rayos de luz

f10-knob-water-lighting = Iluminación del agua
f10-knob-water-lighting-about = Cómo se ilumina el agua

f10-knob-water-reflections = Reflejos del agua
f10-knob-water-reflections-about = Reflejos en el agua

f10-knob-water-refraction = Refracción del agua
f10-knob-water-refraction-about = Lo que se ve a través del agua

f10-knob-water-simulation = Simulación del agua
f10-knob-water-simulation-about = Finura del movimiento del agua: olas y ondas

f10-knob-water-tessellation = Teselación del agua
f10-knob-water-tessellation-about = Finura de la forma de la superficie del agua
f10-knob-water-tessellation-risk = Ultra queda fuera del rango del menú del juego

f10-knob-rt-structure = Estructura RT (BVH)
f10-knob-rt-structure-about = Finura con que el trazado de rayos ve el mundo

f10-knob-rt-sun = Calidad RT del sol
f10-knob-rt-sun-about = Por encima de Bajo, sombras del sol con trazado de rayos

f10-knob-alpha-transmission = Luz a través del follaje
f10-knob-alpha-transmission-about = Luz a través del follaje; Bajo la omite en cosas pequeñas

f10-knob-hair-simulation = Simulación del pelo
f10-knob-hair-simulation-about = Movimiento del pelo; solo se nota cuando se mueve

f10-knob-texture-streaming = Streaming de texturas
f10-knob-texture-streaming-about = Cuánta memoria guarda el juego para texturas

f10-knob-grass-sun-occlusion = Sombras de la hierba
f10-knob-grass-sun-occlusion-about = Sombras de la hierba; Bajo no tiene

f10-knob-draw-distance = Distancia de dibujado (LOD)
f10-knob-draw-distance-about = Hasta dónde conservan las cosas su modelo completo

f10-knob-texture-distance = Distancia de texturas
f10-knob-texture-distance-about = Hasta dónde siguen nítidas las texturas

f10-knob-small-cull = Descarte de objetos pequeños
f10-knob-small-cull-about = No se dibuja lo que sea más pequeño; 0 lo dibuja todo

f10-knob-texture-upgrades = Mejoras de textura/fotograma
f10-knob-texture-upgrades-about = Solo la velocidad: texturas que mejoran en un fotograma

f10-knob-vehicle-detail-bias = Sesgo de detalle de vehículos
f10-knob-vehicle-detail-bias-about = Cuán pronto pasan los vehículos a modelos más simples

f10-knob-screen-space-sun = Ocl. solar screen-space
f10-knob-screen-space-sun-about = Sombras de contacto en personas al sol, de 0 a 1

f10-knob-height-map-sun = Ocl. solar height-map
f10-knob-height-map-sun-about = Sombras en tierras lejanas; se nota con el sol bajo, de 0 a 1

f10-knob-tinted-alpha-occlusion = Ocl. de cristales tintados
f10-knob-tinted-alpha-occlusion-about = Sombras de color del sol a través de vidrio tintado

f10-knob-particle-occlusion = Oclusión solar de partículas
f10-knob-particle-occlusion-about = El humo y el polvo dan sombra al sol

f10-knob-variable-rate-shading = Variable rate shading
f10-knob-variable-rate-shading-about = La hierba y otras cosas se dibujan con menos detalle
f10-knob-variable-rate-shading-risk = La hierba se ve con más grano

f10-knob-skin-scattering = Luz en la piel
f10-knob-skin-scattering-about = Luz suave bajo la piel; se ve de cerca

f10-knob-damage-models = Modelos de daños
f10-knob-damage-models-about = Modelos de las cosas dañadas; solo se nota en los daños

f10-knob-decoration-size = Tamaño del destino de decoración
f10-knob-decoration-size-about = Nitidez de tatuajes y sangre en personas; se nota de cerca

f10-knob-deep-surface = Superficies profundas
f10-knob-deep-surface-about = Suelo que cede, como arena y barro

f10-knob-hair-memory = Memoria del pelo
f10-knob-hair-memory-about = Memoria de vídeo reservada al pelo: de unos 47 a 126 MB

f10-knob-motion-blur = Desenfoque de movimiento
f10-knob-motion-blur-about = Desenfoque del movimiento rápido; nada si todo está quieto

f10-knob-motion-blur-limit = Límite del desenfoque de movimiento
f10-knob-motion-blur-limit-about = El desenfoque más largo; necesita Desenfoque de movimiento y moverse

f10-knob-motion-blur-strength = Fuerza del desenfoque de movimiento
f10-knob-motion-blur-strength-about = Fuerza del desenfoque; necesita Desenfoque de movimiento y moverse

f10-knob-surface-relief = Relieve de superficies
f10-knob-surface-relief-about = Relieve dibujado en superficies planas (paralaje)

f10-knob-rt-local = Sombras RT de lámparas
f10-knob-rt-local-about = Por encima de Bajo, sombras de lámparas con trazado de rayos

f10-knob-rt-far-lights = Sombras RT de luces lejanas
f10-knob-rt-far-lights-about = Sombras de lámparas lejanas; RT del sol por encima de Bajo

f10-knob-see-through-shadows = Tamaño de sombras translúcidas
f10-knob-see-through-shadows-about = Nitidez de las sombras de vidrio y tela

f10-knob-soft-shadows = Sombras suaves
f10-knob-soft-shadows-about = Suavidad de los bordes de las sombras del sol

f10-knob-sharpening = Nitidez
f10-knob-sharpening-about = El del juego; solo actúa con AA temporal y sin upscaler

f10-knob-reflection-samples = Muestras de reflejos
f10-knob-reflection-samples-about = Muestras de los reflejos en screen-space

f10-knob-vehicle-textures = Texturas de vehículos
f10-knob-vehicle-textures-about = Tamaño máximo de las texturas de los vehículos

f10-knob-hd-vehicles = Vehículos con todo el detalle
f10-knob-hd-vehicles-about = Vehículos cercanos con todo el detalle

f10-knob-fog-full-size = Niebla sin límite de tamaño
f10-knob-fog-full-size-about = Niebla a 1/2 del tamaño de la imagen; Desactivado: 3/8

f10-knob-water-reflection-width = Ancho de los reflejos del agua
f10-knob-water-reflection-width-about = Ancho del destino de los reflejos del agua, en píxeles

f10-knob-water-reflection-height = Alto de los reflejos del agua
f10-knob-water-reflection-height-about = Alto del destino de los reflejos del agua, en píxeles

f10-knob-water-screen-reflections = Reflejos screen-space del agua
f10-knob-water-screen-reflections-about = Reflejos en screen-space sobre el agua

f10-knob-water-waves = Olas de la superficie del agua
f10-knob-water-waves-about = Finura de las olas en el agua

f10-knob-weapon-textures = Texturas de armas
f10-knob-weapon-textures-about = Tamaño máximo de las texturas de las armas

f10-knob-time-cycle = Calidad de la hora del día
f10-knob-time-cycle-about = Un nivel de la luz y el clima a lo largo del día

f10-knob-mip-bias = Sesgo de nitidez de texturas
f10-knob-mip-bias-about = Por debajo de 0 las texturas son más nítidas y centellean más

f10-knob-texture-distance-near = Dist. texturas, mat. finos
f10-knob-texture-distance-near-about = Distancia de texturas de los materiales marcados como altos

f10-knob-texture-distance-medium = Dist. texturas, mat. medios
f10-knob-texture-distance-medium-about = Distancia de texturas de los materiales marcados como medios

f10-knob-texture-distance-low = Dist. texturas, mat. simples
f10-knob-texture-distance-low-about = Distancia de texturas de los materiales marcados como bajos

f10-knob-texture-distance-buildings = Dist. texturas, edificios
f10-knob-texture-distance-buildings-about = Distancia de texturas de los edificios

f10-knob-texture-distance-objects = Dist. texturas, objetos
f10-knob-texture-distance-objects-about = Distancia de texturas de los objetos

f10-knob-texture-distance-hd = Dist. texturas, modelos HD
f10-knob-texture-distance-hd-about = Distancia de texturas de los modelos con todo el detalle

f10-knob-texture-distance-orphan-hd = Dist. texturas, HD sueltos
f10-knob-texture-distance-orphan-hd-about = Distancia de texturas de los modelos HD sin modelos lejanos

f10-knob-texture-distance-lod = Dist. texturas, modelos lejanos
f10-knob-texture-distance-lod-about = Distancia de texturas de los modelos lejanos (LOD)

f10-knob-texture-distance-slod1 = Dist. texturas, lejanos 1
f10-knob-texture-distance-slod1-about = Distancia de texturas de los modelos más lejanos, paso 1

f10-knob-texture-distance-slod2 = Dist. texturas, lejanos 2
f10-knob-texture-distance-slod2-about = Distancia de texturas de los modelos más lejanos, paso 2

f10-knob-texture-distance-slod3 = Dist. texturas, lejanos 3
f10-knob-texture-distance-slod3-about = Distancia de texturas de los modelos más lejanos, paso 3

f10-knob-texture-distance-slod4 = Dist. texturas, lejanos 4
f10-knob-texture-distance-slod4-about = Distancia de texturas de los modelos más lejanos, paso 4

f10-knob-lens-flare-size = Tamaño de los destellos de lente
f10-knob-lens-flare-size-about = Tamaño al que se dibujan los destellos de lente

f10-knob-triple-buffering = Triple búfer
f10-knob-triple-buffering-about = El juego usa 3 imágenes por turnos en vez de 2

f10-knob-fullscreen-size = Resolución a pantalla completa
f10-knob-fullscreen-size-about = Tamaño de la imagen

f10-knob-frame-rate-limit = Límite de fotogramas por segundo
f10-knob-frame-rate-limit-about = Máximo de fotogramas por segundo
f10-knob-frame-rate-limit-state = Lo fija Límite de fotogramas

f10-knob-vertical-sync = V-sync
f10-knob-vertical-sync-about = Espera a la pantalla
f10-knob-vertical-sync-state = Lo fija Presentación

f10-knob-ui-overlay = Imagen aparte de la interfaz
f10-knob-ui-overlay-about = La interfaz dibujada a su propio tamaño

f10-knob-ui-size = Resolución de la interfaz
f10-knob-ui-size-about = Tamaño al que se dibuja la interfaz

f10-knob-windowed = En ventana
f10-knob-windowed-about = Ventana o pantalla completa
f10-knob-windowed-state = Siempre una ventana, del tamaño de Resolución de salida

f10-knob-windowed-size = Resolución de la ventana
f10-knob-windowed-size-about = Tamaño de la ventana

f10-knob-ai-behaviour = Comportamiento de la IA
f10-knob-ai-behaviour-about = Comportamiento de los personajes

f10-knob-ai-components = Componentes de la IA
f10-knob-ai-components-about = Partes de la mente de los personajes

f10-knob-ai-motion = Movimiento de la IA
f10-knob-ai-motion-about = A qué distancia la gente se mueve con todo detalle

f10-knob-ai-time-slices = Frecuencia de la IA
f10-knob-ai-time-slices-about = Cuántas veces piensa la gente nueva: de 10 a 25 por segundo

f10-knob-audio-voices = Presupuesto de voces
f10-knob-audio-voices-about = Cuántos sonidos suenan a la vez

f10-knob-audio-ambisonics = Presupuesto de ambiente envolvente
f10-knob-audio-ambisonics-about = Cuánto sonido ambiente suena a la vez

f10-knob-audio-groups = Grupos de entornos sonoros
f10-knob-audio-groups-about = Cuántos sonidos tienen el eco de su propio lugar

f10-knob-audio-metrics = Detalle del entorno sonoro
f10-knob-audio-metrics-about = Finura con que se calcula el eco de un lugar

f10-knob-audio-slow-updates = Menos actualizaciones de sonido
f10-knob-audio-slow-updates-about = Los sonidos siguen a su origen con menos frecuencia

f10-knob-physics = Física
f10-knob-physics-about = Bajo y Medio son más simples; la imagen no cambia
f10-knob-physics-risk = Por debajo de Alto las cosas pueden moverse distinto

f10-knob-anisotropic-filtering = Filtrado anisotrópico
f10-knob-anisotropic-filtering-about = Nitidez de calles y paredes vistas de lado

f10-knob-fsr-sharpening = Nitidez de FSR 4
f10-knob-fsr-sharpening-about = Nitidez que FSR 4 añade a su imagen; 1 es la más fuerte

f10-knob-fur = Pelaje
f10-knob-fur-about = Cuán espeso se ve el pelaje

f10-knob-people-textures = Texturas de personas
f10-knob-people-textures-about = Tamaño máximo de las texturas de las personas

f10-knob-people-prop-textures = Texturas de objetos de personas
f10-knob-people-prop-textures-about = Nitidez de lo que la gente lleva

f10-knob-rt-moving-things = Sombras RT en movimiento
f10-knob-rt-moving-things-about = Cosas en movimiento en las sombras RT de lámparas, de noche; el RT sigue activo

f10-knob-long-shadows = Sombras largas
f10-knob-long-shadows-about = Sombras que llegan más lejos

f10-knob-sharpening-strength = Fuerza de la nitidez
f10-knob-sharpening-strength-about = Fuerza de la nitidez del juego, de 0 a 1

f10-knob-map-smoothing = Suavizado de bordes del mapa
f10-knob-map-smoothing-about = Suavizado de bordes (MSAA) del mapa

f10-knob-graphics-card = Tarjeta gráfica
f10-knob-graphics-card-about = La tarjeta con la que dibuja el juego

f10-knob-monitor = Monitor
f10-knob-monitor-about = El monitor en el que se muestra el juego

hud-real = FPS reales
hud-displayed = mostrados
hud-low = 1% low
hud-compiling = Compilando shaders
hud-left = quedan { $count }
hud-pipelines = Compilando pipelines
hud-ready = Shaders listos
hud-loading = Cargando
hud-recording = Grabando fotogramas
hud-saved = Registro de fotogramas guardado
hud-not-saved = Registro de fotogramas no escrito: el registro dice por qué
hud-unlocked = Logro desbloqueado
hud-found = { $count ->
    [one] { $count } logro encontrado en tu partida
   *[other] { $count } logros encontrados en tu partida
}

achievement-grade-platinum = Platino
achievement-grade-gold = Oro
achievement-grade-silver = Plata
achievement-grade-bronze = Bronce
achievement-hidden = Logro oculto
achievement-hidden-about = Se verá cuando lo desbloquees

f10-achievements-show = Mostrar los logros ocultos
f10-achievements-show-about = También los nombres de los ocultos sin desbloquear y qué hacer para conseguirlos
f10-achievements-show-ask = Cuentan partes de la historia antes de que las juegues. Pulsa otra vez para mostrarlos
f10-achievements-cover = Tapar los logros ocultos
f10-achievements-cover-about = Vuelve a tapar los nombres de los que faltan por desbloquear y qué hacer para conseguirlos
f10-achievements-count = { $unlocked } de { $all } desbloqueados · { $score } de { $most } G
f10-achievements-not-kept = Los logros no se guardan ahora: el registro dice por qué
f10-achievement-unlocked = Desbloqueado el { $day }
f10-achievement-found = En la partida el { $day }
f10-achievement-locked = Bloqueado

## The game's achievements: the names are the game's own ones, what to do is in our words

achievement-1000 = ¡El vicio tiene un precio!
achievement-1000-about = Desbloquea todos los demás
achievement-1 = Just Like Paradise
achievement-1-about = Termina la misión «Día de pesca»
achievement-2 = El paraíso perdido
achievement-2-about = Termina el capítulo 1 de la historia
achievement-3 = T***s, culos y dinero de las drogas
achievement-3-about = Termina el capítulo 2 de la historia
achievement-4 = ¡Vice City, baby!
achievement-4-about = Termina el capítulo 3 de la historia
achievement-5 = En la cima del mundo, mamá
achievement-5-about = Termina el capítulo 4 de la historia
achievement-6 = Hay que saber cuándo dejarlo
achievement-6-about = Termina la última misión de la historia
achievement-7 = ¿Confías en mí?
achievement-7-about = Termina la misión «Desayuno turbulento»
achievement-8 = La banca no siempre gana
achievement-8-about = Termina la misión «El golpe del cártel»
achievement-9 = Cosas de casa
achievement-9-about = Termina la misión «Cosas de críos»
achievement-10 = Dwn nadie
achievement-10-about = Termina la misión «Cabezas de cartel»
achievement-11 = Un golpe de altos vuelos
achievement-11-about = Termina la misión «Robo en el AIVC»
achievement-12 = Tormenta de nieve
achievement-12-about = Termina la misión «Operación Bestia Gloriosa»
achievement-13 = A Long Road
achievement-13-about = Llega al 100 % de progreso
achievement-14 = Cunning Stunts
achievement-14-about = Haz 250 acrobacias
achievement-15 = Quien mucho abarca…
achievement-15-about = Prueba los 9 tipos de actividades
achievement-16 = Puntería fina
achievement-16-about = Gana 42 medallas de oro en los campos de tiro
achievement-17 = Top Fun
achievement-17-about = Gana una carrera de drones en cada uno de los 14 lugares
achievement-18 = Gana pasta, no kudos
achievement-18-about = Gana 20 carreras distintas
achievement-19 = Muérdeme el anzuelo
achievement-19-about = Vence a Cal en un desafío de pesca
achievement-20 = Toquetea la palanca
achievement-20-about = Termina uno de los videojuegos arcade
achievement-21 = Camino a la rehabilitación
achievement-21-about = Termina la última misión de Andy
achievement-22 = No fue un accidente de navegación
achievement-22-about = Termina la última misión de Kenton
achievement-23 = A solas por el asfalto
achievement-23-about = Termina la última misión de Billy
achievement-24 = Extraños y locos
achievement-24-about = Termina 8 series de misiones de extraños
achievement-25 = Oferta y demanda
achievement-25-about = Termina la última misión de Randy
achievement-26 = Spin On This!
achievement-26-about = Termina la última misión de Tyrone
achievement-27 = Actitud mental positiva
achievement-27-about = Medita en todos los lugares de meditación
achievement-28 = Caza mayor
achievement-28-about = Caza un animal único para Bret
achievement-29 = No me toques la baraja
achievement-29-about = Completa 3 colecciones de cromos
achievement-30 = ¡WAiNKea!
achievement-30-about = Usa WAiNK en 100 lugares
achievement-31 = Una cosa más
achievement-31-about = Completa 50 desafíos
achievement-32 = Hot Together
achievement-32-about = Pierde 4 estrellas de búsqueda junto a tu pareja
achievement-33 = Terapia de cheque
achievement-33-about = Atraca 3 tiendas seguidas con la policía detrás, junto a tu pareja
achievement-34 = Whip It Good
achievement-34-about = Escanea 100 vehículos con WAiNK
achievement-35 = En el blanco
achievement-35-about = Acaba con 5 enemigos en una sola concentración de combate
achievement-36 = Atrápame si puedes
achievement-36-about = Despega con un avión de pasajeros robado en el aeropuerto
achievement-37 = Al atanque
achievement-37-about = Acaba con enemigos desde un tanque robado
achievement-38 = De guante blanco
achievement-38-about = Atraca una joyería sin que te vean
achievement-39 = Pánico bancario
achievement-39-about = Atraca 5 cámaras acorazadas y escapa
achievement-40 = El típico golpe por sorpresa
achievement-40-about = Atraca un furgón blindado y escapa
achievement-41 = El estado de la diversión
achievement-41-about = Explora toda Leonida
achievement-42 = Control de plagas
achievement-42-about = Atraca un negocio de cada una de las 9 bandas
achievement-43 = Al principio…
achievement-43-about = Tómate un cóctel en Ocean Beach
achievement-44 = Pecado Capital
achievement-44-about = Sal por el escaparate de un concesionario con el Banshee azul
achievement-45 = ¿Unos bolos?
achievement-45-about = Atraca el Kingpin Bowling y escapa
achievement-46 = Plusmarca personal
achievement-46-about = Sube al máximo la fuerza de Jason y de Lucia
achievement-47 = Los actos pesan más que las palabras
achievement-47-about = Haz 500 cosas que cambien tu perfil criminal
achievement-48 = Mala suerte, supongo
achievement-48-about = Repite el atraco del prólogo solo con Lucia y huye a pie
achievement-49 = La verdad está ahí fuera
achievement-49-about = Descubre qué aparece de noche en el campo
achievement-50 = Pleno
achievement-50-about = Da patadas a 10 peatones desde una moto en 60 segundos
achievement-51 = Dinero nuevecito
achievement-51-about = Blanquea 250 000 $
achievement-52 = Date un capricho
achievement-52-about = Gasta 100 000 $ en tiendas
achievement-53 = Colección a resguardo
achievement-53-about = Ten los 8 garajes
achievement-54 = Siempre a tu disposición
achievement-54-about = Registra 10 vehículos en Scooter Bros.

## The launcher: the converted game files packed again

launcher-repack-title = Mejora de los archivos del juego
launcher-repack-intro = Los archivos del juego convertidos pasan a un formato más reciente, que puede reducir los tirones.
launcher-repack-work = Conversión al formato más reciente
launcher-repack-checking = Comprobación de los archivos: la última vez se cortó
launcher-repack-reclaiming = Liberando espacio en disco
launcher-repack-getting-ready = Preparando
launcher-repack-done = { $done } de { $total } GB
launcher-repack-time-left = Quedan unos { $minutes } min
launcher-repack-time-soon = Calculando el tiempo restante
launcher-why-button = ¿Por qué tarda tanto?
launcher-why-title = Por qué tarda tanto
launcher-repack-why-work = Las texturas y los datos del mundo, ya convertidos, se comprimen de nuevo en un formato que el procesador abre más rápido mientras juegas. Todo se abre, se comprime y se comprueba pieza por pieza: hasta unos 257 GB.
launcher-repack-why-once = Ocurre solo una vez. Puedes parar, jugar y seguir después. Otros programas lo frenan; con más procesador, arriba, va más rápido.
launcher-repack-keeps = Puedes parar en cualquier momento. Lo hecho se conserva, y puedes jugar antes de que termine.
launcher-repack-offer = Los archivos del juego convertidos pueden pasar a un formato más reciente, que puede reducir los tirones. Tarda unos { $minutes } min.
launcher-repack-button = Mejorar archivos
launcher-repack-confirm = Hacen falta unos { $needed } GB libres, y los archivos crecen unos { $grows } GB. Puedes parar en cualquier momento y jugar antes de que termine.
launcher-repack-start = Empezar
launcher-repack-short = Los archivos del juego convertidos pueden pasar a un formato más reciente, pero hacen falta unos { $needed } GB libres. Su disco tiene { $free } GB.
launcher-repack-finished = Los archivos del juego están en el formato más reciente.
launcher-repack-stopped = Lo hecho se conserva, y puedes jugar. El botón de abajo continúa con el resto.

## The launcher: why "Low video memory" is on or off

launcher-low-memory-on = Activado: esta tarjeta tiene { $size } GB.
launcher-low-memory-off = Desactivado: esta tarjeta tiene { $size } GB.
launcher-low-memory-large = Esta tarjeta tiene { $size } GB. Con más de 8 GB está desactivado en el primer inicio.
launcher-low-memory-small = Esta tarjeta tiene { $size } GB. Con 8 GB o menos está activado en el primer inicio, salvo si los gráficos están integrados en el procesador.
launcher-low-memory-open = El próximo inicio del juego lo activa si la tarjeta tiene 8 GB o menos. Esta tarjeta tiene { $size } GB.
launcher-low-memory-unknown = No se pudo leer la memoria de la tarjeta gráfica.
