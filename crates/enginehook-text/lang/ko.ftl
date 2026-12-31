### EngineHook: 한국어 (ko). The source of every text is en.ftl; docs/translating.md says how
### this file is written, checked and tried. Not checked by a native speaker yet.

## Words used in many places

common-on = 켜짐
common-off = 꺼짐
common-default = 기본값
common-custom = 사용자 지정

## The interface language (this setting)

f10-interface-language = 메뉴 언어
f10-interface-language-about = 이 메뉴의 언어

## F10: head, pages and the keys at the bottom

f10-tab-graphics = 그래픽
f10-tab-advanced = 고급
f10-tab-display = 디스플레이
f10-tab-overlay = 오버레이
f10-tab-game = 게임
f10-tab-achievements = 도전 과제
f10-close = 닫기
f10-warning = 실험적: 이 설정들은 게임을 멈추게 하거나 화면을 깨뜨리거나 느리게 만들 수 있습니다. 한 번에 하나씩 바꾸세요.
f10-experimental = 실험적: { $preset } 프로필만 테스트했습니다
f10-experimental-now =
    { $count ->
        [0] 현재: 테스트된 설정
       *[other] 현재: { $count }개가 다름
    }
f10-tried-tested = 테스트됨
f10-tried-experimental = 실험적
f10-tried-as = { $preset }와 같음
f10-note-game = 이 설정들은 세이브에 저장된 값보다 우선합니다

f10-key-up-down = 위 아래
f10-key-left-right = 왼쪽 오른쪽
f10-key-enter = Enter
f10-key-del = Del
f10-key-tab = Tab
f10-key-shift-up-down = Shift + 위 아래
f10-key-esc = Esc
f10-does-choose = 선택
f10-does-change = 변경
f10-does-default = 기본값
f10-does-next-page = 다음 페이지
f10-does-next-group = 다음 그룹
f10-does-close = 닫기
f10-pad-dpad = 방향 패드
f10-pad-a = A, ×
f10-pad-x = X, □
f10-pad-shoulders = LB RB, L1 R1
f10-pad-triggers = LT RT, L2 R2
f10-pad-b = B, ○
f10-does-choose-change = 선택, 변경
f10-does-press = 누르기
f10-does-page = 페이지
f10-does-group = 그룹
f10-saved-on-closing = 닫을 때 저장됨

## F10: what a row shows

f10-mark-now = 즉시
f10-mark-pause = 잠깐 멈춤
f10-mark-next-start = 다음 실행 시
f10-mark-not-used = 아직 사용 안 함
f10-mark-locked = 잠김
f10-mark-no-effect = 효과 없음
f10-mark-not-available = 사용 불가
f10-mark-part-pause = 일부는 잠깐 멈춘 뒤
f10-mark-part-next-start = 일부는 다음 실행 시
f10-reset = 초기화
f10-show = 보기
f10-hide = 숨기기
f10-default-is = 기본값: { $value }
f10-now-is = 현재: { $value }
f10-go-to = { $setting }(으)로 이동
f10-risk-is = 위험: { $risk }
f10-in-game-code = 게임 코드 내 위치: { $section }
f10-section-video = 비디오
f10-section-graphics = 그래픽
f10-section-advanced-graphics = 고급 그래픽
f10-value-another = 다른 값
f10-value-not-read = 아직 읽지 않음
f10-value-with-note = { $value } ({ $note })
f10-note-default = 기본값
f10-note-beyond = 범위 밖
f10-note-none = 없음

f10-applies-now = 즉시 적용
f10-applies-part-pause = 즉시 적용, 일부는 잠깐 멈춘 뒤
f10-applies-part-next-start = 즉시 적용, 일부는 게임을 다음에 실행할 때
f10-applies-pause = 잠깐 멈춘 뒤 적용: 게임이 그래픽을 다시 설정합니다
f10-applies-next-start = 게임을 다음에 실행할 때 적용
f10-applies-not-used = 저장되었지만 이 버전에서는 아직 사용하지 않습니다

f10-only-with-fsr4 = FSR 4 업스케일러에서만
f10-only-with-taa = Temporal AA가 있고 업스케일러가 없을 때만
f10-only-with-first-person = 1인칭 시점이 켜져 있을 때만
f10-no-shading-rate = 이 그래픽 카드는 variable rate shading을 지원하지 않습니다
f10-no-fsr4 = 이 카드에서는 FSR 4를 사용할 수 없습니다
f10-own-refused = 직접 설치한 업스케일러가 시작되지 않았습니다. 로그를 확인하세요

## F10: buttons that are no setting

f10-give-back = 모든 그래픽 설정 초기화
f10-give-back-about = 고급 설정을 포함한 모든 그래픽 설정을 기본값으로 되돌립니다
f10-reset-advanced = 고급 설정 초기화
f10-reset-advanced-about = 이 페이지의 설정을 기본값으로 되돌립니다
f10-unsupported = 효과 없음 또는 불확실
f10-unsupported-about = 게임이 읽지 않는 항목, 불확실한 항목, 다른 줄이 정하는 항목
f10-unsupported-count = 효과 없음 또는 불확실 ({ $count })
f10-unsupported-short = 효과 없음
f10-press-again = 실행하려면 한 번 더 누르세요
f10-profile-note = 해상도와 프레임 제한은 그대로 유지됩니다
f10-preset-note = 실험적: 두 페이지의 주요 품질 단계

## F10: the line at the bottom when something went wrong

f10-status-file-unused = { $file }: { $error } (기본값 사용 중)
f10-status-line-unused = { $file }: { $error } (줄 사용 안 함)
f10-status-not-saved = 저장되지 않음: { $error }
f10-status-not-applied = 적용되지 않음: { $why } ({ $name })
f10-status-graphics-refused = 그래픽 설정이 적용되지 않음: { $name }
f10-status-hdr-changed = 화면의 HDR이 바뀌었습니다. 다음 시작부터 게임에 적용됩니다
f10-scaling = 렌더 { $render } -> 출력 { $output } ({ $how })
f10-scaling-native = 네이티브
f10-scaling-by = { $name }, { $percent } %
f10-scaling-by-active = { $name }, { $percent } %; 사용 중 { $active }
f10-scaling-own = 직접 넣은 업스케일러

## F10: the headings of the graphics settings

f10-group-audio = 오디오
f10-group-distances = 거리와 텍스처
f10-group-light = 빛과 그림자
f10-group-water = 물과 반사
f10-group-people = 사람과 카메라
f10-group-behaviour = AI와 물리
f10-group-system = 그래픽 카드와 화면
f10-group-screen-effects = 화면 효과

## F10: the port's own settings

f10-fps-cap = 프레임 제한
f10-fps-cap-about = 초당 최대 프레임 수. 자동은 모니터를 따릅니다
f10-fps-uncapped = 제한 없음
f10-present = 프레젠트
f10-present-about = V-sync 없음: 지연 최소. VRR이 없는 모니터에서는 테어링이 생깁니다
f10-present-without-vsync = V-sync 없음 (VRR)
f10-present-vsync = V-sync
f10-output = 출력 해상도
f10-output-about = 보이는 화면의 크기. 5120 x 2880은 업스케일러가 필요합니다
f10-upscaler = 업스케일러
f10-upscaler-native = 꺼짐 (네이티브)
f10-upscaler-native-about = 업스케일링 없음, 3840 x 2160까지: 출력 해상도로 렌더링합니다
f10-upscaler-rockstar = Rockstar (게임 자체)
f10-upscaler-rockstar-about = 게임 자체 TAA 업스케일러: 장면은 2/3, TAA로 출력 크기까지
f10-upscaler-fsr4-about = 게임의 TAA 대신 AMD FSR 4를 렌더 스케일로 사용
f10-upscaler-own = 직접 설치한 업스케일러
f10-upscaler-own-about = 게임의 TAA 대신 직접 설치한 업스케일러를 사용
f10-upscaler-own-model = 직접 설치한 업스케일러가 모델을 고릅니다: 자동으로 두세요
f10-render-scale = 렌더 스케일
f10-render-scale-about = FSR 4가 렌더링하는 출력 해상도의 비율. 낮을수록 빠릅니다
f10-scale-native = 100 % (네이티브)
f10-scale-game = 67 % (게임 자체)
f10-scale-100 = 100 %
f10-scale-77 = 77 % (울트라 품질)
f10-scale-67 = 67 % (품질)
f10-scale-59 = 59 % (균형)
f10-scale-50 = 50 % (성능)
f10-fsr4-model = FSR 4 모델
f10-fsr4-model-about = 자동은 그래픽 카드에 맞는 모델을 AMD가 고르게 합니다
f10-auto = 자동
f10-auto-amd = 자동 (AMD)
f10-language = 언어
f10-language-about = 게임의 텍스트와 메뉴 언어
f10-language-auto = 자동 (Windows)
f10-subtitles = 자막
f10-subtitles-about = 캐릭터의 대사를 텍스트로 표시
f10-anti-lag-about = AMD 전용: 그래픽 카드가 한계일 때 입력 지연을 줄입니다
f10-first-person = 1인칭 시점
f10-first-person-about = 켜짐: 키로 전환합니다. 다른 키를 고르지 않았다면 B
f10-first-person-fov = 1인칭 시야각
f10-first-person-fov-about = 걸을 때 좌우로 얼마나 보이는지. 조준경은 바뀌지 않습니다
f10-fov-game = 게임 자체
f10-fov-degrees = { $degrees }도
f10-perf-overlay = 성능 오버레이
f10-perf-overlay-about = 간략: 프레임 속도와 시간. 전체: 부하와 메모리도 표시
f10-perf-compact = 간략
f10-perf-full = 전체
f10-text-size = 글자 크기
f10-text-size-about = 성능 오버레이와 메뉴의 크기
f10-size-small = 작게
f10-size-medium = 보통
f10-size-large = 크게
f10-preset = 모든 품질 레벨
f10-preset-about = 실험적: 두 페이지의 주요 품질 단계
f10-profile = 콘솔 프로필
f10-profile-about = 해당 콘솔과 같은 그래픽. 해상도와 프레임 제한은 유지됩니다
f10-low-memory = 비디오 메모리 부족
f10-low-memory-about = 8 GB 카드용: 등불 그림자와 거울이 거칠어지고 VRAM을 아낍니다
f10-texture-detail = 텍스처 세부 묘사
f10-texture-detail-about = 낮추면 텍스처가 더 가까운 거리부터 흐려지고 VRAM을 아낍니다
f10-grass-distance = 풀 표시 거리
f10-grass-distance-about = 풀이 끝나는 거리
f10-world-distances = 지면과 주변
f10-world-distances-about = 지면과 주변이 단순한 모델로 바뀌는 거리

f10-effect-depth-of-field = 피사계 심도
f10-effect-depth-of-field-about = 초점이 맞지 않는 부분의 흐림. 컷신에도 적용
f10-effect-vignette = 비네트
f10-effect-vignette-about = 항상 모서리를 어둡게 합니다
f10-effect-dark-edges = 어두운 화면 가장자리
f10-effect-dark-edges-about = 비네트와는 별개로 가장자리를 따라 어두워지는 그라데이션
f10-effect-heat-haze = 아지랑이
f10-effect-heat-haze-about = 열기 위에서 일렁이는 공기. 안개와 빛은 그대로
f10-effect-aim-vignette = 조준 시 비네트
f10-effect-aim-vignette-about = 조준 중이거나 빠르게 움직일 때 모서리를 어둡게 합니다

## F10: values of the game's graphics settings

f10-level-low = 낮음
f10-level-medium = 보통
f10-level-high = 높음
f10-level-ultra = 울트라
f10-value-reduced = 낮춤
f10-value-full = 전체
f10-value-half = 절반
f10-value-between = 중간
f10-value-quarter = 1/4
f10-value-eighth = 1/8
f10-value-normal = 보통
f10-value-double = 2배

## F10: why a row of the game's settings is not an ordinary one

f10-state-unread = 효과 없음: 게임이 이 값을 읽지 않습니다

f10-cost-gpu = 높을수록 GPU 시간이 늘어납니다
f10-cost-memory = 높을수록 비디오 메모리를 더 씁니다
f10-cost-both = 높을수록 GPU 시간과 비디오 메모리를 더 씁니다
f10-cost-processor = 낮을수록 프로세서의 부담이 줄어듭니다
f10-cost-on-gpu = 켜면 GPU 시간을 씁니다

## F10: the game's graphics settings: the help of those that show only in some scenes or have fewer levels.
## The names of the settings, and the other helps, are still English.

f10-knob-hair-about = 머리카락 가닥. 가까이에 머리카락이 많을 때 보입니다
f10-knob-tessellation-about = 거친 땅과 벽의 굴곡. 가까이에서 보입니다
f10-knob-decals-about = 총알 자국 같은 새 흔적이 나타나는 거리
f10-knob-terrain-about = 지면의 선명도. 빠르게 움직일 때 보입니다
f10-knob-trees-about = 바람 속 나무와 반사 속 나무. 움직일 때 보입니다
f10-knob-planar-reflections-about = 거울 품질. 거울이 화면에 있을 때만 보입니다
f10-knob-hair-simulation-about = 머리카락의 움직임. 움직일 때만 보입니다
f10-knob-alpha-transmission-about = 나뭇잎을 통과하는 빛. 낮음은 작은 물체에서 생략
f10-knob-grass-sun-occlusion-about = 풀 그림자. 낮음에는 없습니다
f10-knob-texture-upgrades-about = 속도만: 한 프레임에 선명해지는 텍스처 수
f10-knob-screen-space-sun-about = 햇빛 속 인물의 접촉 그림자, 0~1
f10-knob-height-map-sun-about = 먼 땅의 그림자. 해가 낮을 때 보입니다. 0~1
f10-knob-damage-models-about = 손상된 물체의 모델. 손상에서만 보입니다
f10-knob-decoration-size-about = 인물의 문신과 피의 선명도. 가까이에서 보입니다
f10-knob-motion-blur-about = 빠른 움직임의 흐림. 움직임이 없으면 없습니다
f10-knob-motion-blur-limit-about = 가장 긴 흐림. Motion blur와 움직임이 필요
f10-knob-motion-blur-strength-about = 흐림의 세기. Motion blur와 움직임이 필요
f10-knob-rt-far-lights-about = 밤의 먼 가로등 RT 그림자. RT sun이 낮음보다 높아야 함
f10-knob-rt-moving-things-about = 밤, 램프 RT 그림자 속 움직이는 물체. RT는 켜진 상태 유지
f10-knob-sharpening-about = 게임 자체 기능. Temporal AA가 있고 업스케일러가 없을 때만 작동
f10-knob-hd-vehicles-about = 가까운 차량을 최고 디테일로 표시
f10-knob-physics-about = 낮음과 중간은 더 단순한 물리. 화면은 바뀌지 않습니다
f10-knob-reflections-about = 반사 맵: 낮음 128 px, 높음 256 px

## The achievements' grades, and what stands in the place of a hidden one until it is unlocked

achievement-grade-platinum = 플래티넘
achievement-grade-gold = 골드
achievement-grade-silver = 실버
achievement-grade-bronze = 브론즈
achievement-hidden = 숨겨진 도전 과제
achievement-hidden-about = 달성하면 표시됩니다

f10-achievements-show = 숨겨진 도전 과제 표시
f10-achievements-show-about = 아직 달성하지 않은 숨겨진 도전 과제의 이름과 조건도 표시합니다
f10-achievements-show-ask = 플레이하기 전에 스토리 일부가 드러납니다. 표시하려면 다시 누르세요
f10-achievements-cover = 숨겨진 도전 과제 가리기
f10-achievements-cover-about = 아직 달성하지 않은 숨겨진 도전 과제의 이름과 조건을 다시 가립니다
f10-achievements-count = { $all }개 중 { $unlocked }개 달성 · { $score } / { $most } G
f10-achievements-not-kept = 지금은 도전 과제가 저장되지 않습니다. 이유는 로그에 있습니다
f10-achievement-unlocked = { $day } 달성
f10-achievement-found = { $day } 저장 파일
f10-achievement-locked = 미달성

## The game's achievements: the names are the game's own ones, what to do is in our words

achievement-1000 = 콧대 높은 바이스!
achievement-1000-about = 나머지를 모두 달성하기
achievement-1 = 낙원이나 다름없는
achievement-1-about = 미션 '낚으러 가기' 완료하기
achievement-2 = 잃어버린 낙원
achievement-2-about = 스토리 챕터 1 완료하기
achievement-3 = *탱이, 엉덩이, 마약 자금
achievement-3-about = 스토리 챕터 2 완료하기
achievement-4 = 바이스 시티, 베이비!
achievement-4-about = 스토리 챕터 3 완료하기
achievement-5 = 세상은 우리 거다
achievement-5-about = 스토리 챕터 4 완료하기
achievement-6 = 떠날 때를 알아야 돼
achievement-6-about = 스토리의 마지막 미션 완료하기
achievement-7 = 믿어
achievement-7-about = 미션 '바쁜 아침' 완료하기
achievement-8 = 은행을 털어버려
achievement-8-about = 미션 '카르텔 습격' 완료하기
achievement-9 = 가족 문제
achievement-9-about = 미션 '애들 장난' 완료하기
achievement-10 = DWNFALL
achievement-10-about = 미션 '헤드라이너' 완료하기
achievement-11 = 고중량 하이재킹
achievement-11-about = 미션 'VCIA 테이크다운' 완료하기
achievement-12 = 눈 폭풍
achievement-12-about = 미션 '세비지 글로리 작전' 완료하기
achievement-13 = 머나먼 길
achievement-13-about = 진행도 100% 달성하기
achievement-14 = 교활한 스턴트
achievement-14-about = 스턴트 250회 성공하기
achievement-15 = 넓고 얕게
achievement-15-about = 9가지 활동을 모두 해 보기
achievement-16 = 명사수
achievement-16-about = 사격장에서 금메달 42개 따기
achievement-17 = 탑 펀
achievement-17-about = 14곳 모두에서 드론 레이스 우승하기
achievement-18 = 영광 대신 현금을
achievement-18-about = 서로 다른 레이스 20개에서 우승하기
achievement-19 = 내 미끼를 걸고
achievement-19-about = 낚시 대결에서 칼 이기기
achievement-20 = 스틱 조작꾼
achievement-20-about = 오락실 게임 하나를 끝까지 깨기
achievement-21 = 재활의 길
achievement-21-about = 앤디의 마지막 미션 완료하기
achievement-22 = 이건 보트 사고가 아니었어
achievement-22-about = 켄튼의 마지막 미션 완료하기
achievement-23 = 외로운 라이더
achievement-23-about = 빌리의 마지막 미션 완료하기
achievement-24 = 낯선 사람과 괴짜
achievement-24-about = 낯선 사람의 연속 미션 8개 완료하기
achievement-25 = 수요와 공급
achievement-25-about = 랜디의 마지막 미션 완료하기
achievement-26 = 스핀 온 디스!
achievement-26-about = 타이론의 마지막 미션 완료하기
achievement-27 = 긍정적으로 생각해 보자
achievement-27-about = 모든 명상 장소에서 명상하기
achievement-28 = 멋진 사냥감
achievement-28-about = 브렛을 위해 특별한 동물 사냥하기
achievement-29 = 내 덱에 손대지 마
achievement-29-about = 수집 카드 3세트 완성하기
achievement-30 = WAiNK 고인물
achievement-30-about = 100곳에서 WAiNK 사용하기
achievement-31 = 마지막 하나
achievement-31-about = 챌린지 50개 완료하기
achievement-32 = 뜨거운 동행
achievement-32-about = 파트너와 함께 별 4개 수배 따돌리기
achievement-33 = 쇼핑 치료
achievement-33-about = 수배 중에 파트너와 상점 3곳을 연달아 털기
achievement-34 = 차차 알아가기
achievement-34-about = WAiNK로 차량 100대 스캔하기
achievement-35 = 건슬링어
achievement-35-about = 전투 집중 한 번에 적 5명 쓰러뜨리기
achievement-36 = 캐치 미 이프 유 캔
achievement-36-about = 공항에서 훔친 여객기로 이륙하기
achievement-37 = 탱크에 도전하기
achievement-37-about = 훔친 탱크로 적 쓰러뜨리기
achievement-38 = 은밀한 도둑
achievement-38-about = 들키지 않고 보석상 털기
achievement-39 = 최대 인출
achievement-39-about = 은행 금고 5곳을 털고 도망치기
achievement-40 = 고전적 블리츠 플레이
achievement-40-about = 현금 수송 차량을 털고 도망치기
achievement-41 = 낭만의 주
achievement-41-about = 리오나이다 전체 탐험하기
achievement-42 = 해충 구제
achievement-42-about = 9개 갱단의 근거지를 하나씩 털기
achievement-43 = 처음에는…
achievement-43-about = 오션 비치에서 칵테일 마시기
achievement-44 = 캐피탈 피해
achievement-44-about = 파란 Banshee로 매장 유리창을 뚫고 나가기
achievement-45 = 볼링 치러 가자
achievement-45-about = Kingpin Bowling을 털고 도망치기
achievement-46 = 개인 최고 기록
achievement-46-about = 제이슨과 루시아의 근력을 최대로 올리기
achievement-47 = 말보다 행동이 중요하다
achievement-47-about = 범죄 프로필을 바꾸는 행동 500번 하기
achievement-48 = 재수가 없어서겠죠
achievement-48-about = 루시아 혼자 프롤로그의 강도를 다시 하고 걸어서 도망치기
achievement-49 = 진실은 저 너머에
achievement-49-about = 밤에 시골에 무엇이 나타나는지 보기
achievement-50 = 10개의 핀
achievement-50-about = 60초 안에 오토바이에서 행인 10명 걷어차기
achievement-51 = 센트 모아 태산
achievement-51-about = $250,000 세탁하기
achievement-52 = 나를 위한 선물
achievement-52-about = 상점에서 $100,000 쓰기
achievement-53 = 작은 상자들
achievement-53-about = 차고 8곳을 모두 소유하기
achievement-54 = 난 현장 담당의…
achievement-54-about = Scooter Bros.에 차량 10대 등록하기

## The launcher: the converted game files packed again

launcher-repack-title = 게임 파일 개선
launcher-repack-intro = 변환된 게임 파일을 새 형식으로 바꿉니다. 게임의 끊김이 줄어들 수 있습니다.
launcher-repack-work = 새 형식으로 변환 중
launcher-repack-checking = 파일 확인 중: 지난번 작업이 중간에 끊겼습니다
launcher-repack-reclaiming = 디스크 공간 확보 중
launcher-repack-getting-ready = 준비 중
launcher-repack-done = { $done } / { $total } GB
launcher-repack-time-left = 약 { $minutes }분 남음
launcher-repack-time-soon = 남은 시간 계산 중
launcher-why-button = 왜 이렇게 오래 걸리나요?
launcher-why-title = 오래 걸리는 이유
launcher-repack-why-work = 이미 변환된 텍스처와 월드 데이터를 플레이 중에 프로세서가 더 빨리 열 수 있는 형식으로 다시 압축합니다. 모든 데이터를 하나씩 풀고, 다시 압축하고, 확인합니다. 최대 약 257GB입니다.
launcher-repack-why-once = 한 번만 합니다. 멈추고 게임을 한 뒤 나중에 이어서 할 수 있습니다. 다른 프로그램이 있으면 느려지고, 위에서 프로세서 사용을 늘리면 빨라집니다.
launcher-repack-keeps = 언제든지 멈출 수 있습니다. 끝난 부분은 유지되며, 다 끝나기 전에도 게임을 할 수 있습니다.
launcher-repack-offer = 변환된 게임 파일을 새 형식으로 바꿀 수 있습니다. 게임의 끊김이 줄어들 수 있습니다. 약 { $minutes }분 걸립니다.
launcher-repack-button = 파일 개선
launcher-repack-confirm = 약 { $needed } GB의 빈 공간이 필요하고, 파일은 약 { $grows } GB 커집니다. 언제든지 멈출 수 있고 끝나기 전에도 게임을 할 수 있습니다.
launcher-repack-start = 시작
launcher-repack-short = 변환된 게임 파일을 새 형식으로 바꿀 수 있지만 약 { $needed } GB의 빈 공간이 필요합니다. 해당 드라이브의 빈 공간은 { $free } GB입니다.
launcher-repack-finished = 게임 파일이 새 형식으로 바뀌었습니다.
launcher-repack-stopped = 끝난 부분은 유지되며 게임을 할 수 있습니다. 나머지는 아래 버튼으로 계속합니다.

## The launcher: why "Low video memory" is on or off

launcher-low-memory-on = 켜짐: 이 카드는 { $size } GB입니다.
launcher-low-memory-off = 꺼짐: 이 카드는 { $size } GB입니다.
launcher-low-memory-large = 이 카드는 { $size } GB입니다. 8 GB보다 크면 처음 시작할 때 꺼져 있습니다.
launcher-low-memory-small = 이 카드는 { $size } GB입니다. 8 GB 이하이면 처음 시작할 때 켜져 있습니다. 프로세서 내장 그래픽은 제외됩니다.
launcher-low-memory-open = 카드가 8 GB 이하이면 다음에 게임을 시작할 때 켜집니다. 이 카드는 { $size } GB입니다.
launcher-low-memory-unknown = 그래픽 카드의 메모리를 읽을 수 없었습니다.
