### EngineHook: Português (Brasil) (pt-br). The source of every text is en.ftl; docs/translating.md says how
### this file is written, checked and tried. Not checked by a native speaker yet.

## Words used in many places

common-on = Ativado
common-off = Desativado
common-default = Padrão
common-custom = Personalizado

## The interface language (this setting)

f10-interface-language = Idioma do menu
f10-interface-language-about = Idioma deste menu

## F10: head, pages and the keys at the bottom

f10-tab-graphics = Gráficos
f10-tab-advanced = Avançado
f10-tab-display = Tela
f10-tab-overlay = Overlay
f10-tab-game = Jogo
f10-tab-achievements = Conquistas
f10-close = Fechar
f10-warning = Experimental: estas opções podem travar o jogo, estragar a imagem ou deixá-lo lento. Mude uma de cada vez.
f10-experimental = Experimental: só o perfil { $preset } foi testado
f10-experimental-now =
    { $count ->
        [0] Agora: como testado
        [one] Agora: { $count } opção diferente
       *[other] Agora: { $count } opções diferentes
    }
f10-tried-tested = Testado
f10-tried-experimental = Experimental
f10-tried-as = Como { $preset }
f10-note-game = Estas opções prevalecem sobre o que um jogo salvo lembra

f10-key-up-down = Cima Baixo
f10-key-left-right = Esquerda Direita
f10-key-enter = Enter
f10-key-del = Del
f10-key-tab = Tab
f10-key-shift-up-down = Shift + Cima Baixo
f10-key-esc = Esc
f10-does-choose = escolher
f10-does-change = mudar
f10-does-default = padrão
f10-does-next-page = próxima página
f10-does-next-group = próximo grupo
f10-does-close = fechar
f10-pad-dpad = Direcional
f10-pad-a = A, X
f10-pad-x = X, Quadrado
f10-pad-shoulders = LB RB, L1 R1
f10-pad-triggers = LT RT, L2 R2
f10-pad-b = B, Círculo
f10-does-choose-change = escolher, mudar
f10-does-press = pressionar
f10-does-page = página
f10-does-group = grupo
f10-saved-on-closing = Salvo ao fechar

## F10: what a row shows

f10-mark-now = Na hora
f10-mark-pause = Pausa curta
f10-mark-next-start = Próximo início
f10-mark-not-used = Ainda sem uso
f10-mark-locked = Bloqueado
f10-mark-no-effect = Sem efeito
f10-mark-not-available = Indisponível
f10-mark-part-pause = Em parte após uma pausa curta
f10-mark-part-next-start = Em parte no próximo início
f10-reset = Redefinir
f10-show = Mostrar
f10-hide = Ocultar
f10-default-is = Padrão: { $value }
f10-now-is = Agora: { $value }
f10-go-to = Ir para { $setting }
f10-risk-is = Risco: { $risk }
f10-in-game-code = No código do jogo: { $section }
f10-section-video = Vídeo
f10-section-graphics = Gráficos
f10-section-advanced-graphics = Gráficos avançados
f10-value-another = outro valor
f10-value-not-read = ainda não lido
f10-value-with-note = { $value } ({ $note })
f10-note-default = padrão
f10-note-beyond = além
f10-note-none = nenhum

f10-applies-now = Vale na hora
f10-applies-part-pause = Vale na hora, uma parte após uma pausa curta
f10-applies-part-next-start = Vale na hora, uma parte no próximo início do jogo
f10-applies-pause = Vale após uma pausa curta: o jogo prepara os gráficos de novo
f10-applies-next-start = Vale no próximo início do jogo
f10-applies-not-used = Salvo, mas ainda não usado por esta versão

f10-only-with-fsr4 = Só com o upscaler FSR 4
f10-only-with-taa = Só com AA temporal e sem upscaler
f10-only-with-first-person = Só com a visão em primeira pessoa ativada
f10-no-shading-rate = Esta placa de vídeo não tem variable rate shading
f10-no-fsr4 = FSR 4 não está disponível nesta placa
f10-own-refused = Seu próprio upscaler não iniciou, veja o log

## F10: buttons that are no setting

f10-give-back = Redefinir todas as opções gráficas
f10-give-back-about = Cada opção gráfica volta ao padrão, as avançadas também
f10-reset-advanced = Redefinir as opções avançadas
f10-reset-advanced-about = As opções desta página voltam aos padrões
f10-unsupported = Sem efeito ou em dúvida
f10-unsupported-about = O que o jogo não lê, o que está em dúvida e o que outra linha decide
f10-unsupported-count = Sem efeito ou em dúvida ({ $count })
f10-unsupported-short = Sem efeito
f10-window-mode = Modo de janela
f10-window-mode-about = Em janela, ou sem bordas em toda a tela, até sair
f10-to-full-screen = Mudar para tela cheia
f10-to-window = Mudar para janela
f10-press-again = Pressione de novo para fazer
f10-profile-note = A resolução e o limite de quadros ficam como estão
f10-preset-note = Experimental: os níveis das duas páginas

## F10: the line at the bottom when something went wrong

f10-status-file-unused = { $file }: { $error } (padrões em uso)
f10-status-line-unused = { $file }: { $error } (linha sem uso)
f10-status-not-saved = não salvo: { $error }
f10-status-not-applied = Não aplicado: { $why } ({ $name })
f10-status-graphics-refused = opções gráficas não aplicadas: { $name }
f10-status-hdr-changed = O HDR da tela mudou: o jogo acompanha no próximo início
f10-scaling = Render { $render } -> Saída { $output } ({ $how })
f10-scaling-native = nativa
f10-scaling-by = { $name }, { $percent } %
f10-scaling-by-active = { $name }, { $percent } %; ativo { $active }
f10-scaling-own = seu próprio upscaler

## F10: the headings of the graphics settings

f10-group-audio = Áudio
f10-group-distances = Distâncias e texturas
f10-group-light = Luz e sombras
f10-group-water = Água e reflexos
f10-group-people = Pessoas e câmera
f10-group-behaviour = IA e física
f10-group-system = Placa e tela
f10-group-screen-effects = Efeitos de tela

## F10: the port's own settings

f10-fps-cap = Limite de quadros
f10-fps-cap-about = Máximo de quadros por segundo; Auto segue o monitor
f10-fps-uncapped = Sem limite
f10-present = Apresentação
f10-present-about = Sem V-sync: menor atraso; tearing em um monitor sem VRR
f10-present-without-vsync = Sem V-sync (VRR)
f10-present-vsync = V-sync
f10-output = Resolução de saída
f10-output-about = Tamanho da imagem que você vê; 5120 x 2880 precisa de um upscaler
f10-upscaler = Upscaler
f10-upscaler-native = Desativado (nativa)
f10-upscaler-native-about = Sem upscaling, até 3840 x 2160: renderiza na resolução de saída
f10-upscaler-rockstar = Rockstar (o do jogo)
f10-upscaler-rockstar-about = O upscaler TAA do jogo: cena a 2/3, TAA até a saída
f10-upscaler-fsr4-about = AMD FSR 4 no lugar do TAA do jogo, na escala de renderização
f10-upscaler-own = Seu próprio upscaler
f10-upscaler-own-about = O upscaler que você instalou, no lugar do TAA do jogo
f10-upscaler-own-model = Seu próprio upscaler escolhe o modelo: deixe em Auto
f10-render-scale = Escala de renderização
f10-render-scale-about = Parte da resolução de saída que o FSR 4 renderiza; menor é mais rápido
f10-scale-native = 100 % (nativa)
f10-scale-game = 67 % (a do jogo)
f10-scale-100 = 100 %
f10-scale-77 = 77 % (Ultra qualidade)
f10-scale-67 = 67 % (Qualidade)
f10-scale-59 = 59 % (Equilibrado)
f10-scale-50 = 50 % (Desempenho)
f10-fsr4-model = Modelo do FSR 4
f10-fsr4-model-about = Auto deixa a AMD escolher o modelo adequado à placa de vídeo
f10-auto = Auto
f10-auto-amd = Auto (AMD)
f10-language = Idioma
f10-language-about = Idioma dos textos e menus do jogo
f10-language-auto = Auto (Windows)
f10-subtitles = Legendas
f10-subtitles-about = O que os personagens dizem, em texto
f10-anti-lag-about = Só AMD: menos atraso de entrada quando o limite é a placa de vídeo
f10-first-person = Visão em primeira pessoa
f10-first-person-about = Ativado: uma tecla alterna, B se você não escolheu outra
f10-first-person-fov = Campo de visão em primeira pessoa
f10-first-person-fov-about = O quanto você vê para os lados a pé; as miras não mudam
f10-fov-game = O do jogo
f10-fov-degrees = { $degrees } graus
f10-perf-overlay = Overlay de desempenho
f10-perf-overlay-about = Compacto mostra também tempo de quadro e 1% low; Completo, carga e memória
f10-perf-fps = Só FPS
f10-perf-compact = Compacto
f10-perf-full = Completo
f10-text-size = Tamanho do texto
f10-text-size-about = Tamanho do texto do menu
f10-size-small = Pequeno
f10-size-medium = Médio
f10-size-large = Grande
f10-counter-corner = Posição do contador
f10-counter-corner-about = O canto da tela para o contador e seus avisos
f10-corner-top-left = Superior esquerdo
f10-corner-top-right = Superior direito
f10-corner-bottom-left = Inferior esquerdo
f10-corner-bottom-right = Inferior direito
f10-counter-size = Tamanho do contador
f10-counter-size-about = Tamanho do contador e de seus avisos; segue a altura da tela
f10-preset = Todos os níveis de qualidade
f10-preset-about = Experimental: os níveis principais das duas páginas
f10-profile = Perfil de console
f10-profile-about = Gráficos como naquele console; resolução e limite de quadros ficam
f10-low-memory = Pouca memória de vídeo
f10-low-memory-about = Para placas de 8 GB: sombras de lâmpadas e espelhos mais simples, menos VRAM
f10-texture-detail = Detalhe das texturas
f10-texture-detail-about = Quão cedo as texturas suavizam com a distância
f10-grass-distance = Distância da grama
f10-grass-distance-about = Onde a grama termina
f10-world-distances = Terreno e arredores
f10-world-distances-about = Onde o chão e os arredores passam a modelos mais simples

f10-effect-depth-of-field = Profundidade de campo
f10-effect-depth-of-field-about = Desfoque do que está fora de foco, também nas cenas
f10-effect-vignette = Vinheta
f10-effect-vignette-about = Cantos mais escuros o tempo todo
f10-effect-dark-edges = Bordas escuras da tela
f10-effect-dark-edges-about = Um degradê escuro ao longo das bordas, além da vinheta
f10-effect-heat-haze = Névoa de calor
f10-effect-heat-haze-about = O ar que treme sobre o calor; névoa e luz ficam
f10-effect-aim-vignette = Vinheta ao mirar
f10-effect-aim-vignette-about = Cantos mais escuros ao mirar ou ao se mover rápido

## F10: values of the game's graphics settings

f10-level-low = Baixo
f10-level-medium = Médio
f10-level-high = Alto
f10-level-ultra = Ultra
f10-value-reduced = Reduzido
f10-value-full = Inteiro
f10-value-half = Metade
f10-value-between = Intermediário
f10-value-quarter = Um quarto
f10-value-eighth = Um oitavo
f10-value-normal = Normal
f10-value-double = Dobro

## F10: why a row of the game's settings is not an ordinary one

f10-state-unread = Nenhum efeito encontrado: nada no jogo lê isto
f10-state-reset-only = Nenhum efeito encontrado: uma mudança só causa uma reinicialização de quadros
f10-state-unseen = Nenhum efeito visível conhecido
f10-risk-may-crash = Pode travar o jogo
f10-risk-beyond = Seus valores «além» ficam fora da faixa do menu do jogo
f10-state-set-by-output = Definido por Resolução de saída
f10-state-port-chooses = O port escolhe com suas próprias opções de tela

f10-cost-gpu = Mais alto custa mais tempo de GPU
f10-cost-memory = Mais alto ocupa mais memória de vídeo
f10-cost-both = Mais alto custa tempo de GPU e memória de vídeo
f10-cost-processor = Mais baixo dá menos trabalho ao processador
f10-cost-on-gpu = Ligado custa tempo de GPU
f10-cost-on-both = Ligado custa tempo de GPU e memória de vídeo
f10-cost-on-processor = Ligado dá menos trabalho ao processador
f10-cost-fewer = Mais alto desenha menos e poupa tempo de GPU
f10-cost-lower-gpu = Mais baixo custa mais tempo de GPU
f10-cost-full-memory = Inteiro ocupa mais memória de vídeo
f10-cost-full-gpu = Inteiro é o que mais custa tempo de GPU
f10-cost-darker = Mais alto as deixa mais escuras
f10-cost-blur = Mais alto desfoca mais
f10-cost-draw-distance = Mais baixo é mais rápido e poupa até cerca de 390 MB de vídeo
f10-cost-sun = Ultra é o que mais custa; Médio o que menos, não Baixo
f10-cost-strength = 0 desliga; os outros custam o mesmo tempo de GPU
f10-cost-upgrades = Mais alto: nítidas antes, mas um quadro pode demorar mais
f10-cost-rt-structure = Baixo poupa cerca de 120 MB, mas foi mais lento no nosso teste
f10-cost-shading = Ligado poupa de 0,1 a 0,6 ms por quadro
f10-cost-triple = Ligado ocupa 63 MB a mais em 4K; não vimos ganho
f10-cost-grass = Mais perto poupa GPU: 0,1 a 0,2 ms com a linha seguinte
f10-cost-nearer = Mais perto poupa tempo de GPU
f10-cost-texture-detail = 50 % poupa cerca de 245 MB de memória de vídeo

## Names of techniques (LOD, BVH, RT, TAA, MSAA, FSR) stay as they are.

f10-knob-ambient-lighting = Iluminação ambiente
f10-knob-ambient-lighting-about = Sombra suave nos cantos e onde as coisas se tocam

f10-knob-sun-cascades = Sombras do sol
f10-knob-sun-cascades-about = Nitidez das sombras do sol

f10-knob-global-illumination = Iluminação global
f10-knob-global-illumination-about = Luz que rebate nas coisas, e reflexos

f10-knob-hair = Cabelo
f10-knob-hair-about = Mechas de cabelo; visível com muito cabelo de perto

f10-knob-lighting = Iluminação
f10-knob-lighting-about = Baixo desliga algumas partes da luz

f10-knob-local-light-maps = Sombras de luzes locais
f10-knob-local-light-maps-about = Nitidez das sombras das lâmpadas

f10-knob-planar-reflections = Espelhos
f10-knob-planar-reflections-about = Qualidade dos espelhos; visível só com um espelho à vista

f10-knob-particles = Partículas
f10-knob-particles-about = Fumaça, faíscas e fogo

f10-knob-reflections = Reflexos
f10-knob-reflections-about = Mapas de reflexo: Baixo 128 px, Alto 256 px

f10-knob-taa = AA temporal
f10-knob-taa-about = Suaviza as bordas; Desligado as deixa serrilhadas

f10-knob-tessellation = Tesselação
f10-knob-tessellation-about = Relevo de chão e paredes irregulares; visível de perto

f10-knob-decals = Decalques
f10-knob-decals-about = A que distância aparecem marcas novas, como buracos de bala

f10-knob-particle-lighting = Iluminação das partículas
f10-knob-particle-lighting-about = Como fumaça, faíscas e poeira recebem a luz

f10-knob-scattering-volume = Volume de dispersão
f10-knob-scattering-volume-about = Dispersão da luz no ar

f10-knob-terrain = Terreno
f10-knob-terrain-about = Nitidez do chão; visível ao se mover rápido

f10-knob-terrain-sun-maps = Sombras do terreno
f10-knob-terrain-sun-maps-about = Sombras que o terreno projeta

f10-knob-trees = Árvores
f10-knob-trees-about = Árvores ao vento e nos reflexos; visível em movimento

f10-knob-imposters = Impostores
f10-knob-imposters-about = Nitidez das imagens planas das coisas distantes

f10-knob-volumetrics-lighting = Iluminação volumétrica
f10-knob-volumetrics-lighting-about = Finura da luz que atravessa a névoa

f10-knob-volumetrics-raymarch = Raymarch volumétrico
f10-knob-volumetrics-raymarch-about = Suavidade da névoa e dos raios de luz

f10-knob-water-lighting = Iluminação da água
f10-knob-water-lighting-about = Como a água é iluminada

f10-knob-water-reflections = Reflexos da água
f10-knob-water-reflections-about = Reflexos na água

f10-knob-water-refraction = Refração da água
f10-knob-water-refraction-about = O que aparece através da água

f10-knob-water-simulation = Simulação da água
f10-knob-water-simulation-about = Finura do movimento da água: ondas e ondulações

f10-knob-water-tessellation = Tesselação da água
f10-knob-water-tessellation-about = Finura da forma da superfície da água
f10-knob-water-tessellation-risk = Ultra fica fora da faixa do menu do jogo

f10-knob-rt-structure = Estrutura RT (BVH)
f10-knob-rt-structure-about = Finura com que o ray tracing vê o mundo

f10-knob-rt-sun = Qualidade RT do sol
f10-knob-rt-sun-about = Acima de Baixo, sombras do sol com ray tracing

f10-knob-alpha-transmission = Luz através da folhagem
f10-knob-alpha-transmission-about = Luz através da folhagem; Baixo a omite em coisas pequenas

f10-knob-hair-simulation = Simulação do cabelo
f10-knob-hair-simulation-about = Movimento do cabelo; visível só quando ele se move

f10-knob-texture-streaming = Streaming de texturas
f10-knob-texture-streaming-about = Quanta memória o jogo guarda para texturas

f10-knob-grass-sun-occlusion = Sombras da grama
f10-knob-grass-sun-occlusion-about = Sombras da grama; Baixo não tem

f10-knob-draw-distance = Distância de desenho (LOD)
f10-knob-draw-distance-about = Até onde as coisas mantêm o modelo completo

f10-knob-texture-distance = Distância das texturas
f10-knob-texture-distance-about = Até onde as texturas ficam nítidas

f10-knob-small-cull = Descarte de objetos pequenos
f10-knob-small-cull-about = O que for menor não é desenhado; 0 desenha tudo

f10-knob-texture-upgrades = Melhorias de textura/quadro
f10-knob-texture-upgrades-about = Só a velocidade: texturas que melhoram em um quadro

f10-knob-vehicle-detail-bias = Viés de detalhe dos veículos
f10-knob-vehicle-detail-bias-about = Quão cedo os veículos passam a modelos mais simples

f10-knob-screen-space-sun = Ocl. solar screen-space
f10-knob-screen-space-sun-about = Sombras de contato em pessoas ao sol, de 0 a 1

f10-knob-height-map-sun = Ocl. solar height-map
f10-knob-height-map-sun-about = Sombras em terras distantes; visível com o sol baixo, de 0 a 1

f10-knob-tinted-alpha-occlusion = Ocl. de vidros coloridos
f10-knob-tinted-alpha-occlusion-about = Sombras coloridas do sol através de vidro colorido

f10-knob-particle-occlusion = Oclusão solar das partículas
f10-knob-particle-occlusion-about = Fumaça e poeira fazem sombra ao sol

f10-knob-variable-rate-shading = Variable rate shading
f10-knob-variable-rate-shading-about = A grama e outras coisas são desenhadas com menos detalhe
f10-knob-variable-rate-shading-risk = A grama fica mais granulada

f10-knob-skin-scattering = Luz na pele
f10-knob-skin-scattering-about = Luz suave sob a pele; vista de perto

f10-knob-damage-models = Modelos de dano
f10-knob-damage-models-about = Modelos das coisas danificadas; visível só nos danos

f10-knob-decoration-size = Tamanho do alvo de decoração
f10-knob-decoration-size-about = Nitidez de tatuagens e sangue nas pessoas; visível de perto

f10-knob-deep-surface = Superfícies profundas
f10-knob-deep-surface-about = Chão que cede, como areia e lama

f10-knob-hair-memory = Memória do cabelo
f10-knob-hair-memory-about = Memória de vídeo reservada ao cabelo: de cerca de 47 a 126 MB

f10-knob-motion-blur = Desfoque de movimento
f10-knob-motion-blur-about = Desfoque de movimento rápido; nada se tudo está parado

f10-knob-motion-blur-limit = Limite do desfoque de movimento
f10-knob-motion-blur-limit-about = O desfoque mais longo; precisa de Desfoque de movimento e de movimento

f10-knob-motion-blur-strength = Força do desfoque de movimento
f10-knob-motion-blur-strength-about = Força do desfoque; precisa de Desfoque de movimento e de movimento

f10-knob-surface-relief = Relevo das superfícies
f10-knob-surface-relief-about = Relevo desenhado em superfícies planas (paralaxe)

f10-knob-rt-local = Sombras RT de lâmpadas
f10-knob-rt-local-about = Acima de Baixo, sombras das lâmpadas com ray tracing

f10-knob-rt-far-lights = Sombras RT de luzes distantes
f10-knob-rt-far-lights-about = Sombras de lâmpadas distantes; RT do sol acima de Baixo

f10-knob-see-through-shadows = Tamanho das sombras translúcidas
f10-knob-see-through-shadows-about = Nitidez das sombras de vidro e tecido

f10-knob-soft-shadows = Sombras suaves
f10-knob-soft-shadows-about = Suavidade das bordas das sombras do sol

f10-knob-sharpening = Nitidez
f10-knob-sharpening-about = A do jogo; só age com AA temporal e sem upscaler

f10-knob-reflection-samples = Amostras de reflexo
f10-knob-reflection-samples-about = Amostras dos reflexos em screen-space

f10-knob-vehicle-textures = Texturas dos veículos
f10-knob-vehicle-textures-about = Tamanho máximo das texturas dos veículos

f10-knob-hd-vehicles = Veículos com detalhe total
f10-knob-hd-vehicles-about = Veículos próximos com detalhe total

f10-knob-fog-full-size = Névoa sem limite de tamanho
f10-knob-fog-full-size-about = Névoa a 1/2 do tamanho da imagem; Desligado: 3/8

f10-knob-water-reflection-width = Largura dos reflexos da água
f10-knob-water-reflection-width-about = Largura do alvo dos reflexos da água, em pixels

f10-knob-water-reflection-height = Altura dos reflexos da água
f10-knob-water-reflection-height-about = Altura do alvo dos reflexos da água, em pixels

f10-knob-water-screen-reflections = Reflexos screen-space da água
f10-knob-water-screen-reflections-about = Reflexos em screen-space na água

f10-knob-water-waves = Ondas da superfície da água
f10-knob-water-waves-about = Finura das ondas na água

f10-knob-weapon-textures = Texturas das armas
f10-knob-weapon-textures-about = Tamanho máximo das texturas das armas

f10-knob-time-cycle = Qualidade da hora do dia
f10-knob-time-cycle-about = Um nível da luz e do clima ao longo do dia

f10-knob-mip-bias = Viés de nitidez das texturas
f10-knob-mip-bias-about = Abaixo de 0 as texturas ficam mais nítidas e cintilam mais

f10-knob-texture-distance-near = Dist. texturas, mat. finos
f10-knob-texture-distance-near-about = Distância das texturas dos materiais marcados como altos

f10-knob-texture-distance-medium = Dist. texturas, mat. médios
f10-knob-texture-distance-medium-about = Distância das texturas dos materiais marcados como médios

f10-knob-texture-distance-low = Dist. texturas, mat. simples
f10-knob-texture-distance-low-about = Distância das texturas dos materiais marcados como baixos

f10-knob-texture-distance-buildings = Dist. texturas, prédios
f10-knob-texture-distance-buildings-about = Distância das texturas dos prédios

f10-knob-texture-distance-objects = Dist. texturas, objetos
f10-knob-texture-distance-objects-about = Distância das texturas dos objetos

f10-knob-texture-distance-hd = Dist. texturas, modelos HD
f10-knob-texture-distance-hd-about = Distância das texturas dos modelos com detalhe total

f10-knob-texture-distance-orphan-hd = Dist. texturas, HD avulsos
f10-knob-texture-distance-orphan-hd-about = Distância das texturas dos modelos HD sem modelos distantes

f10-knob-texture-distance-lod = Dist. texturas, modelos distantes
f10-knob-texture-distance-lod-about = Distância das texturas dos modelos distantes (LOD)

f10-knob-texture-distance-slod1 = Dist. texturas, distantes 1
f10-knob-texture-distance-slod1-about = Distância das texturas dos modelos mais distantes, passo 1

f10-knob-texture-distance-slod2 = Dist. texturas, distantes 2
f10-knob-texture-distance-slod2-about = Distância das texturas dos modelos mais distantes, passo 2

f10-knob-texture-distance-slod3 = Dist. texturas, distantes 3
f10-knob-texture-distance-slod3-about = Distância das texturas dos modelos mais distantes, passo 3

f10-knob-texture-distance-slod4 = Dist. texturas, distantes 4
f10-knob-texture-distance-slod4-about = Distância das texturas dos modelos mais distantes, passo 4

f10-knob-lens-flare-size = Tamanho dos lens flares
f10-knob-lens-flare-size-about = Tamanho em que os lens flares são desenhados

f10-knob-triple-buffering = Buffer triplo
f10-knob-triple-buffering-about = O jogo alterna 3 imagens em vez de 2

f10-knob-fullscreen-size = Resolução em tela cheia
f10-knob-fullscreen-size-about = Tamanho da imagem

f10-knob-frame-rate-limit = Limite de quadros por segundo
f10-knob-frame-rate-limit-about = Máximo de quadros por segundo
f10-knob-frame-rate-limit-state = Definido por Limite de quadros

f10-knob-vertical-sync = V-sync
f10-knob-vertical-sync-about = Espera pela tela
f10-knob-vertical-sync-state = Definido por Apresentação

f10-knob-ui-overlay = Imagem separada da interface
f10-knob-ui-overlay-about = A interface desenhada em tamanho próprio

f10-knob-ui-size = Resolução da interface
f10-knob-ui-size-about = Tamanho em que a interface é desenhada

f10-knob-windowed = Em janela
f10-knob-windowed-about = Janela ou tela cheia
f10-knob-windowed-state = Sempre uma janela, do tamanho de Resolução de saída

f10-knob-windowed-size = Resolução da janela
f10-knob-windowed-size-about = Tamanho da janela

f10-knob-ai-behaviour = Comportamento da IA
f10-knob-ai-behaviour-about = Comportamento dos personagens

f10-knob-ai-components = Componentes da IA
f10-knob-ai-components-about = Partes da mente dos personagens

f10-knob-ai-motion = Movimento da IA
f10-knob-ai-motion-about = A que distância as pessoas se movem com todos os detalhes

f10-knob-ai-time-slices = Frequência da IA
f10-knob-ai-time-slices-about = Com que frequência pensam os novos: 10 a 25 vezes por segundo

f10-knob-audio-voices = Orçamento de vozes
f10-knob-audio-voices-about = Quantos sons tocam ao mesmo tempo

f10-knob-audio-ambisonics = Orçamento de ambiente surround
f10-knob-audio-ambisonics-about = Quanto som ambiente toca ao mesmo tempo

f10-knob-audio-groups = Grupos de ambientes sonoros
f10-knob-audio-groups-about = Quantos sons têm o eco do próprio lugar

f10-knob-audio-metrics = Detalhe do ambiente sonoro
f10-knob-audio-metrics-about = Finura com que o eco de um lugar é calculado

f10-knob-audio-slow-updates = Menos atualizações de som
f10-knob-audio-slow-updates-about = Os sons seguem sua origem com menos frequência

f10-knob-physics = Física
f10-knob-physics-about = Baixo e Médio são mais simples; a imagem não muda
f10-knob-physics-risk = Abaixo de Alto as coisas podem se mover de outro jeito

f10-knob-anisotropic-filtering = Filtro anisotrópico
f10-knob-anisotropic-filtering-about = Nitidez de ruas e paredes vistas de lado

f10-knob-fsr-sharpening = Nitidez do FSR 4
f10-knob-fsr-sharpening-about = Nitidez que o FSR 4 dá à sua imagem; 1 é a mais forte

f10-knob-fur = Pelagem
f10-knob-fur-about = Quão espessa parece a pelagem

f10-knob-people-textures = Texturas das pessoas
f10-knob-people-textures-about = Tamanho máximo das texturas das pessoas

f10-knob-people-prop-textures = Texturas dos itens das pessoas
f10-knob-people-prop-textures-about = Nitidez do que as pessoas vestem e carregam

f10-knob-rt-moving-things = Sombras RT em movimento
f10-knob-rt-moving-things-about = Coisas em movimento nas sombras RT de lâmpadas, à noite; o RT continua ligado

f10-knob-long-shadows = Sombras longas
f10-knob-long-shadows-about = Sombras que chegam mais longe

f10-knob-sharpening-strength = Força da nitidez
f10-knob-sharpening-strength-about = Força da nitidez do jogo, de 0 a 1

f10-knob-map-smoothing = Suavização das bordas do mapa
f10-knob-map-smoothing-about = Suavização de bordas (MSAA) do mapa

f10-knob-graphics-card = Placa de vídeo
f10-knob-graphics-card-about = A placa com que o jogo desenha

f10-knob-monitor = Monitor
f10-knob-monitor-about = O monitor em que o jogo aparece

hud-real = FPS reais
hud-displayed = exibidos
hud-low = 1% low
hud-compiling = Compilando shaders
hud-left = restam { $count }
hud-pipelines = Compilando pipelines
hud-ready = Shaders prontos
hud-loading = Carregando
hud-recording = Gravando quadros
hud-saved = Registro de quadros salvo
hud-not-saved = Registro de quadros não gravado: o log diz por quê
hud-unlocked = Conquista desbloqueada
hud-found = { $count ->
    [one] { $count } conquista encontrada no seu save
   *[other] { $count } conquistas encontradas no seu save
}

achievement-grade-platinum = Platina
achievement-grade-gold = Ouro
achievement-grade-silver = Prata
achievement-grade-bronze = Bronze
achievement-hidden = Conquista oculta
achievement-hidden-about = Aparece quando for desbloqueada

f10-achievements-show = Mostrar conquistas ocultas
f10-achievements-show-about = Também os nomes das ocultas ainda bloqueadas e o que fazer para obtê-las
f10-achievements-show-ask = Elas contam partes da história antes de você jogar. Pressione de novo para mostrar
f10-achievements-cover = Cobrir as conquistas ocultas
f10-achievements-cover-about = Cobre de novo os nomes das ainda bloqueadas e o que fazer para obtê-las
f10-achievements-count = { $unlocked } de { $all } desbloqueadas · { $score } de { $most } G
f10-achievements-not-kept = As conquistas não estão sendo salvas: o log diz por quê
f10-achievement-unlocked = Desbloqueada em { $day }
f10-achievement-found = No jogo salvo em { $day }
f10-achievement-locked = Bloqueada

## The game's achievements: the names are the game's own ones, what to do is in our words

achievement-1000 = Vice City cobra caro!
achievement-1000-about = Desbloqueie todas as outras
achievement-1 = Vivendo no Paraíso
achievement-1-about = Termine a missão "Tá nervoso? Vai pescar"
achievement-2 = Paraíso perdido
achievement-2-about = Termine o capítulo 1 da história
achievement-3 = T***, rabeta, droga e grana
achievement-3-about = Termine o capítulo 2 da história
achievement-4 = Vice City, baby!
achievement-4-about = Termine o capítulo 3 da história
achievement-5 = No topo do mundo
achievement-5-about = Termine o capítulo 4 da história
achievement-6 = Tem que saber a hora de sair
achievement-6-about = Termine a última missão da história
achievement-7 = Confia
achievement-7-about = Termine a missão "Café da manhã pra viagem"
achievement-8 = Fechando a conta
achievement-8-about = Termine a missão "Golpe do cartel"
achievement-9 = Questões de família
achievement-9-about = Termine a missão "Brincadeira de criança"
achievement-10 = DWNGRADE
achievement-10-about = Termine a missão "Atrações principais"
achievement-11 = Extraviado
achievement-11-about = Termine a missão "Turbulência no Aeroporto de Vice City"
achievement-12 = Empoderado
achievement-12-about = Termine a missão "Operação glória brutal"
achievement-13 = Longa estrada
achievement-13-about = Chegue a 100% de conclusão
achievement-14 = Manobras e crânios rachados
achievement-14-about = Faça 250 manobras
achievement-15 = Pau pra toda obra
achievement-15-about = Experimente os 9 tipos de atividade
achievement-16 = O atirador
achievement-16-about = Ganhe 42 medalhas de ouro nos estandes de tiro
achievement-17 = Top Fun
achievement-17-about = Vença uma corrida de drones em cada um dos 14 locais
achievement-18 = Sempre no corre
achievement-18-about = Vença 20 corridas diferentes
achievement-19 = Pega na minha vara
achievement-19-about = Vença o Cal em um desafio de pesca
achievement-20 = Meia-lua e soco
achievement-20-about = Zere um dos jogos de fliperama
achievement-21 = Rumo à reabilitação
achievement-21-about = Termine a última missão da Andy
achievement-22 = Não foi acidente de barco
achievement-22-about = Termine a última missão do Kenton
achievement-23 = Estrada solitária
achievement-23-about = Termine a última missão do Billy
achievement-24 = Estranhos e doidos
achievement-24-about = Termine 8 séries de missões de estranhos
achievement-25 = Oferta e procura
achievement-25-about = Termine a última missão do Randy
achievement-26 = Spin On This!
achievement-26-about = Termine a última missão do Tyrone
achievement-27 = Pensamentos positivos
achievement-27-about = Medite em todos os locais de meditação
achievement-28 = Presa fácil
achievement-28-about = Cace um animal único para o Bret
achievement-29 = Não toca no meu baralho
achievement-29-about = Complete 3 conjuntos de cartas colecionáveis
achievement-30 = Só no WAiNK
achievement-30-about = Use o WAiNK em 100 lugares
achievement-31 = Só mais uma coisa
achievement-31-about = Complete 50 desafios
achievement-32 = Pressão a dois
achievement-32-about = Despiste 4 estrelas de procurado junto com o parceiro
achievement-33 = Banho de loja
achievement-33-about = Roube 3 lojas seguidas sendo procurado, junto com o parceiro
achievement-34 = Autos achados
achievement-34-about = Escaneie 100 veículos com o WAiNK
achievement-35 = Pontaria focada
achievement-35-about = Derrube 5 inimigos em um só foco de combate
achievement-36 = Prenda-me se for capaz
achievement-36-about = Decole em um avião comercial roubado no aeroporto
achievement-37 = Tanquinho invejável
achievement-37-about = Derrube inimigos com um tanque roubado
achievement-38 = Mão leve
achievement-38-about = Roube uma joalheria sem ser notado
achievement-39 = Sacou, vazou
achievement-39-about = Roube 5 cofres de banco e fuja
achievement-40 = Jogada ensaiada clássica
achievement-40-about = Roube um carro-forte e fuja
achievement-41 = O Estado da Curtição
achievement-41-about = Explore toda Leonida
achievement-42 = Fazendo a limpa
achievement-42-about = Roube uma operação de cada uma das 9 gangues
achievement-43 = No início…
achievement-43-about = Tome um coquetel em Ocean Beach
achievement-44 = Infração capital
achievement-44-about = Saia pela vitrine de uma concessionária com o Banshee azul
achievement-45 = Bora pro boliche
achievement-45-about = Roube o Kingpin Bowling e fuja
achievement-46 = Recorde pessoal
achievement-46-about = Leve ao máximo a força do Jason e da Lucia
achievement-47 = Melhor fazer do que falar
achievement-47-about = Faça 500 coisas que mudam o perfil criminal
achievement-48 = Azar, eu acho
achievement-48-about = Refaça o assalto do prólogo só com a Lucia e fuja a pé
achievement-49 = A verdade está lá fora
achievement-49-about = Descubra o que aparece à noite no interior
achievement-50 = Strike
achievement-50-about = Chute 10 pedestres de cima de uma moto em 60 segundos
achievement-51 = Lavou, tá novo
achievement-51-about = Lave US$ 250.000
achievement-52 = Eu mereço
achievement-52-about = Gaste US$ 100.000 em lojas
achievement-53 = Tudo reservado
achievement-53-about = Tenha todas as 8 garagens
achievement-54 = Tá na mão
achievement-54-about = Registre 10 veículos na Scooter Bros.

## The launcher: the converted game files packed again

launcher-repack-title = Melhoria dos arquivos do jogo
launcher-repack-intro = Os arquivos do jogo convertidos passam para um formato mais novo, que pode reduzir os engasgos.
launcher-repack-work = Conversão para o formato mais novo
launcher-repack-checking = Verificação dos arquivos: a última vez foi interrompida
launcher-repack-reclaiming = Liberando espaço em disco
launcher-repack-getting-ready = Preparando
launcher-repack-done = { $done } de { $total } GB
launcher-repack-time-left = Faltam cerca de { $minutes } min
launcher-repack-time-soon = Calculando o tempo restante
launcher-why-button = Por que demora tanto?
launcher-why-title = Por que demora tanto
launcher-repack-why-work = As texturas e os dados do mundo, já convertidos, são compactados de novo em um formato que o processador abre mais rápido enquanto você joga. Tudo é aberto, compactado e verificado peça por peça: até cerca de 257 GB.
launcher-repack-why-once = Acontece só uma vez. Você pode parar, jogar e continuar depois. Outros programas atrasam; com mais processador, acima, fica mais rápido.
launcher-repack-keeps = Você pode parar a qualquer momento. O que foi feito fica, e você pode jogar antes de terminar.
launcher-repack-offer = Os arquivos do jogo convertidos podem passar para um formato mais novo, que pode reduzir os engasgos. Leva cerca de { $minutes } min.
launcher-repack-button = Melhorar arquivos
launcher-repack-confirm = Precisa de cerca de { $needed } GB livres, e os arquivos crescem cerca de { $grows } GB. Você pode parar a qualquer momento e jogar antes de terminar.
launcher-repack-start = Iniciar
launcher-repack-short = Os arquivos do jogo convertidos podem passar para um formato mais novo, mas isso precisa de cerca de { $needed } GB livres. O disco deles tem { $free } GB.
launcher-repack-finished = Os arquivos do jogo estão no formato mais novo.
launcher-repack-stopped = O que foi feito fica, e você pode jogar. O botão abaixo continua com o resto.

## The launcher: why "Low video memory" is on or off

launcher-low-memory-on = Ligado: esta placa tem { $size } GB.
launcher-low-memory-off = Desligado: esta placa tem { $size } GB.
launcher-low-memory-large = Esta placa tem { $size } GB. Com mais de 8 GB fica desligado na primeira inicialização.
launcher-low-memory-small = Esta placa tem { $size } GB. Com 8 GB ou menos fica ligado na primeira inicialização, exceto se os gráficos forem integrados ao processador.
launcher-low-memory-open = A próxima inicialização do jogo liga isto se a placa tiver 8 GB ou menos. Esta placa tem { $size } GB.
launcher-low-memory-unknown = Não foi possível ler a memória da placa de vídeo.
