### EngineHook: Русский (ru). The source of every text is en.ftl; docs/translating.md says how
### this file is written, checked and tried. Not checked by a native speaker yet.

## Words used in many places

common-on = Вкл.
common-off = Выкл.
common-default = По умолчанию
common-custom = Своё

## The interface language (this setting)

f10-interface-language = Язык меню
f10-interface-language-about = Язык этого меню

## F10: head, pages and the keys at the bottom

f10-tab-graphics = Графика
f10-tab-advanced = Расширенные
f10-tab-display = Экран
f10-tab-overlay = Оверлей
f10-tab-game = Игра
f10-tab-achievements = Достижения
f10-close = Закрыть
f10-warning = Экспериментально: эти настройки могут обрушить игру, испортить картинку или замедлить её. Меняйте по одной.
f10-experimental = Экспериментально: проверен только профиль { $preset }
f10-experimental-now =
    { $count ->
        [0] Сейчас: как в проверенном
        [one] Сейчас: { $count } отличие
        [few] Сейчас: { $count } отличия
        [many] Сейчас: { $count } отличий
       *[other] Сейчас: { $count } отличия
    }
f10-tried-tested = Проверено
f10-tried-experimental = Эксперимент
f10-tried-as = Как { $preset }
f10-note-game = Эти настройки важнее того, что помнит сохранение

f10-key-up-down = Вверх Вниз
f10-key-left-right = Влево Вправо
f10-key-enter = Enter
f10-key-del = Del
f10-key-tab = Tab
f10-key-shift-up-down = Shift + Вверх Вниз
f10-key-esc = Esc
f10-does-choose = выбрать
f10-does-change = изменить
f10-does-default = по умолчанию
f10-does-next-page = след. страница
f10-does-next-group = след. группа
f10-does-close = закрыть
f10-pad-dpad = Крестовина
f10-pad-a = A, Крест
f10-pad-x = X, Квадрат
f10-pad-shoulders = LB RB, L1 R1
f10-pad-triggers = LT RT, L2 R2
f10-pad-b = B, Круг
f10-does-choose-change = выбрать, изменить
f10-does-press = нажать
f10-does-page = страница
f10-does-group = группа
f10-saved-on-closing = Сохраняется при закрытии

## F10: what a row shows

f10-mark-now = Сразу
f10-mark-pause = Короткая пауза
f10-mark-next-start = След. запуск
f10-mark-not-used = Не используется
f10-mark-locked = Заблокировано
f10-mark-no-effect = Нет эффекта
f10-mark-not-available = Недоступно
f10-mark-part-pause = Частично после короткой паузы
f10-mark-part-next-start = Частично при следующем запуске
f10-reset = Сброс
f10-show = Показать
f10-hide = Скрыть
f10-default-is = По умолчанию: { $value }
f10-now-is = Сейчас: { $value }
f10-go-to = Перейти к: { $setting }
f10-risk-is = Риск: { $risk }
f10-in-game-code = В коде игры: { $section }
f10-section-video = Видео
f10-section-graphics = Графика
f10-section-advanced-graphics = Расширенная графика
f10-value-another = другое значение
f10-value-not-read = ещё не прочитано
f10-value-with-note = { $value } ({ $note })
f10-note-default = по умолчанию
f10-note-beyond = за пределами
f10-note-none = нет

f10-applies-now = Применяется сразу
f10-applies-part-pause = Применяется сразу, часть после короткой паузы
f10-applies-part-next-start = Применяется сразу, часть при следующем запуске игры
f10-applies-pause = Применяется после короткой паузы: игра заново настраивает графику
f10-applies-next-start = Применяется при следующем запуске игры
f10-applies-not-used = Сохранено, но эта версия пока этого не использует

f10-only-with-fsr4 = Только с апскейлером FSR 4
f10-only-with-taa = Только с Temporal AA и без апскейлера
f10-only-with-first-person = Только с включённым видом от первого лица
f10-no-shading-rate = У этой видеокарты нет variable rate shading
f10-no-fsr4 = FSR 4 недоступен на этой видеокарте
f10-own-refused = Ваш собственный апскейлер не запустился, смотрите лог

## F10: buttons that are no setting

f10-give-back = Сбросить все настройки графики
f10-give-back-about = Каждая настройка графики возвращается к значению по умолчанию, дополнительные тоже
f10-reset-advanced = Сбросить дополнительные настройки
f10-reset-advanced-about = Настройки этой страницы возвращаются к значениям по умолчанию
f10-unsupported = Без эффекта или под вопросом
f10-unsupported-about = Что игра не читает, что под вопросом и что задаёт другая строка
f10-unsupported-count = Без эффекта или под вопросом ({ $count })
f10-unsupported-short = Без эффекта
f10-press-again = Нажмите ещё раз, чтобы выполнить
f10-profile-note = Разрешение и предел кадров остаются как есть
f10-preset-note = Экспериментально: основные уровни обеих страниц

## F10: the line at the bottom when something went wrong

f10-status-file-unused = { $file }: { $error } (используются значения по умолчанию)
f10-status-line-unused = { $file }: { $error } (строка не используется)
f10-status-not-saved = не сохранено: { $error }
f10-status-not-applied = Не применено: { $why } ({ $name })
f10-status-graphics-refused = настройки графики не применены: { $name }
f10-status-hdr-changed = HDR экрана изменился: игра учтёт это при следующем запуске
f10-scaling = Рендер { $render } -> Вывод { $output } ({ $how })
f10-scaling-native = нативно
f10-scaling-by = { $name }, { $percent } %
f10-scaling-by-active = { $name }, { $percent } %; активен { $active }
f10-scaling-own = свой апскейлер

## F10: the headings of the graphics settings

f10-group-audio = Звук
f10-group-distances = Дальность и текстуры
f10-group-light = Свет и тени
f10-group-water = Вода и отражения
f10-group-people = Люди и камера
f10-group-behaviour = ИИ и физика
f10-group-system = Видеокарта и экран
f10-group-screen-effects = Экранные эффекты

## F10: the port's own settings

f10-fps-cap = Предел кадров
f10-fps-cap-about = Максимум кадров в секунду; Авто следует за монитором
f10-fps-uncapped = Без предела
f10-present = Вывод кадров
f10-present-about = Без V-sync: наименьшая задержка; разрывы на мониторе без VRR
f10-present-without-vsync = Без V-sync (VRR)
f10-present-vsync = V-sync
f10-output = Выходное разрешение
f10-output-about = Размер картинки, которую вы видите; 5120 x 2880 требует апскейлера
f10-upscaler = Апскейлер
f10-upscaler-native = Выкл. (нативное)
f10-upscaler-native-about = Без апскейлинга, до 3840 x 2160: рендер в выходном разрешении
f10-upscaler-rockstar = Rockstar (игровой)
f10-upscaler-rockstar-about = Собственный TAA-апскейлер игры: сцена в 2/3, TAA до выходного размера
f10-upscaler-fsr4-about = AMD FSR 4 вместо TAA игры, в масштабе рендера
f10-upscaler-own = Ваш собственный апскейлер
f10-upscaler-own-about = Установленный вами апскейлер вместо TAA игры
f10-upscaler-own-model = Ваш апскейлер сам выбирает модель: оставьте Авто
f10-render-scale = Масштаб рендера
f10-render-scale-about = Доля выходного разрешения, которую рендерит FSR 4; меньше — быстрее
f10-scale-native = 100 % (нативное)
f10-scale-game = 67 % (как в игре)
f10-scale-100 = 100 %
f10-scale-77 = 77 % (Ультракачество)
f10-scale-67 = 67 % (Качество)
f10-scale-59 = 59 % (Баланс)
f10-scale-50 = 50 % (Производительность)
f10-fsr4-model = Модель FSR 4
f10-fsr4-model-about = Авто даёт AMD выбрать модель, подходящую видеокарте
f10-auto = Авто
f10-auto-amd = Авто (AMD)
f10-language = Язык
f10-language-about = Язык текстов и меню игры
f10-language-auto = Авто (Windows)
f10-subtitles = Субтитры
f10-subtitles-about = То, что говорят персонажи, текстом
f10-anti-lag-about = Только AMD: меньше задержка ввода, когда всё упирается в видеокарту
f10-first-person = Вид от первого лица
f10-first-person-about = Вкл.: переключается клавишей, B, если вы не выбрали другую
f10-first-person-fov = Поле зрения от первого лица
f10-first-person-fov-about = Насколько широко вы видите по сторонам пешком; прицелы не меняются
f10-fov-game = Как в игре
f10-fov-degrees = { $degrees }°
f10-perf-overlay = Оверлей производительности
f10-perf-overlay-about = Компактный: частота и время кадра. Полный: ещё нагрузка и память
f10-perf-compact = Компактный
f10-perf-full = Полный
f10-text-size = Размер текста
f10-text-size-about = Размер оверлея производительности и меню
f10-size-small = Мелкий
f10-size-medium = Средний
f10-size-large = Крупный
f10-preset = Все уровни качества
f10-preset-about = Экспериментально: основные уровни обеих страниц
f10-profile = Профиль консоли
f10-profile-about = Графика как на этой консоли; разрешение и предел кадров остаются
f10-low-memory = Мало видеопамяти
f10-low-memory-about = Для карт с 8 ГБ: тени ламп и зеркала грубее, меньше VRAM
f10-texture-detail = Детализация текстур
f10-texture-detail-about = Ниже: текстуры раньше размываются с расстоянием, меньше VRAM
f10-grass-distance = Дальность травы
f10-grass-distance-about = Где кончается трава
f10-world-distances = Земля и окружение
f10-world-distances-about = Где земля и окружение сменяются простыми моделями

f10-effect-depth-of-field = Глубина резкости
f10-effect-depth-of-field-about = Размытие того, что не в фокусе, в том числе в роликах
f10-effect-vignette = Виньетка
f10-effect-vignette-about = Тёмные углы всё время
f10-effect-dark-edges = Тёмные края экрана
f10-effect-dark-edges-about = Тёмный градиент вдоль краёв, помимо виньетки
f10-effect-heat-haze = Марево
f10-effect-heat-haze-about = Воздух, дрожащий над жаром; туман и свет остаются
f10-effect-aim-vignette = Виньетка при прицеливании
f10-effect-aim-vignette-about = Тёмные углы при прицеливании или быстром движении

## F10: values of the game's graphics settings

f10-level-low = Низкий
f10-level-medium = Средний
f10-level-high = Высокий
f10-level-ultra = Ультра
f10-value-reduced = Сниженный
f10-value-full = Полный
f10-value-half = Половина
f10-value-between = Среднее
f10-value-quarter = Четверть
f10-value-eighth = Восьмая
f10-value-normal = Обычный
f10-value-double = Двойной

## F10: why a row of the game's settings is not an ordinary one

f10-state-unread = Эффект не найден: игра это нигде не читает

f10-cost-gpu = Выше: больше времени GPU
f10-cost-memory = Выше: больше видеопамяти
f10-cost-both = Выше: больше времени GPU и видеопамяти
f10-cost-processor = Ниже: меньше работы для процессора
f10-cost-on-gpu = Включено: тратит время GPU

## F10: the game's graphics settings: the help of those that show only in some scenes or have fewer levels.
## The names of the settings, and the other helps, are still English.

f10-knob-hair-about = Пряди волос; видно вблизи, когда волос много
f10-knob-tessellation-about = Рельеф неровной земли и стен; видно вблизи
f10-knob-decals-about = С какого расстояния появляются новые следы, например от пуль
f10-knob-terrain-about = Чёткость земли; видно при быстром движении
f10-knob-trees-about = Деревья на ветру и в отражениях; видно в движении
f10-knob-planar-reflections-about = Качество зеркал; видно, только когда зеркало в кадре
f10-knob-hair-simulation-about = Движение волос; видно, только когда они движутся
f10-knob-alpha-transmission-about = Свет сквозь листву; Низкий убирает его на мелких предметах
f10-knob-grass-sun-occlusion-about = Тени травы; Низкий без них
f10-knob-texture-upgrades-about = Только скорость: сколько текстур улучшается за кадр
f10-knob-screen-space-sun-about = Контактные тени на людях на солнце, от 0 до 1
f10-knob-height-map-sun-about = Тени на дальней земле; видно при низком солнце, от 0 до 1
f10-knob-damage-models-about = Модели повреждённых предметов; видно только на повреждениях
f10-knob-decoration-size-about = Чёткость татуировок и крови на людях; видно вблизи
f10-knob-motion-blur-about = Размытие быстрого движения; без движения его нет
f10-knob-motion-blur-limit-about = Самое длинное размытие; нужны Motion blur и движение
f10-knob-motion-blur-strength-about = Сила размытия; нужны Motion blur и движение
f10-knob-rt-far-lights-about = RT-тени дальних фонарей, ночью; нужно RT sun выше Низкий
f10-knob-rt-moving-things-about = Движущееся в RT-тенях ламп, ночью; RT остаётся включённым
f10-knob-sharpening-about = Резкость самой игры; только с Temporal AA и без апскейлера
f10-knob-hd-vehicles-about = Ближние машины с полной детализацией
f10-knob-physics-about = Низкий и Средний проще; картинка не меняется
f10-knob-reflections-about = Карты отражений: Низкий 128 px, Высокий 256 px

## The achievements' grades, and what stands in the place of a hidden one until it is unlocked

achievement-grade-platinum = Платина
achievement-grade-gold = Золото
achievement-grade-silver = Серебро
achievement-grade-bronze = Бронза
achievement-hidden = Скрытое достижение
achievement-hidden-about = Откроется после получения

f10-achievements-show = Показать скрытые достижения
f10-achievements-show-about = Также названия скрытых, которые ещё не получены, и что для них нужно
f10-achievements-show-ask = Они раскрывают части сюжета до того, как вы их пройдёте. Нажмите ещё раз, чтобы показать
f10-achievements-cover = Закрыть скрытые достижения
f10-achievements-cover-about = Снова закрывает названия тех, которые ещё не получены, и что для них нужно
f10-achievements-count = Получено { $unlocked } из { $all } · { $score } из { $most } G
f10-achievements-not-kept = Достижения сейчас не сохраняются: причина в журнале
f10-achievement-unlocked = Получено { $day }
f10-achievement-found = В сохранении { $day }
f10-achievement-locked = Не получено

## The game's achievements: the names are the game's own ones, what to do is in our words

achievement-1000 = У порока есть цена!
achievement-1000-about = Получите все остальные
achievement-1 = Как в раю
achievement-1-about = Завершите задание «Крупный улов»
achievement-2 = Потерянный рай
achievement-2-about = Завершите 1-ю главу истории
achievement-3 = С****и, ж**ы, наркоденьги
achievement-3-about = Завершите 2-ю главу истории
achievement-4 = Вайс-Сити, детка!
achievement-4-about = Завершите 3-ю главу истории
achievement-5 = Я на вершине мира, мам
achievement-5-about = Завершите 4-ю главу истории
achievement-6 = Важно вовремя соскочить
achievement-6-about = Завершите последнее задание истории
achievement-7 = Ты веришь мне?
achievement-7-about = Завершите задание «Утренний моцион»
achievement-8 = Сорвать банк
achievement-8-about = Завершите задание «Ограбление картеля»
achievement-9 = Дела семейные
achievement-9-about = Завершите задание «Недетские забавы»
achievement-10 = Смени пластинку
achievement-10-about = Завершите задание «Гвоздь программы»
achievement-11 = Предполетная подготовка
achievement-11-about = Завершите задание «Разборка в МАВС»
achievement-12 = Снежная буря
achievement-12-about = Завершите задание «Операция „Звериная ярость“»
achievement-13 = Долгая дорога
achievement-13-about = Пройдите игру на 100 %
achievement-14 = Лихачи и трюкачи
achievement-14-about = Сделайте 250 трюков
achievement-15 = Широкий круг интересов
achievement-15-about = Попробуйте все 9 видов занятий
achievement-16 = Стрелок
achievement-16-about = Получите 42 золотые медали на стрельбищах
achievement-17 = Top Fun
achievement-17-about = Выиграйте гонку дронов в каждом из 14 мест
achievement-18 = Зарабатывать надо деньги, а не признание
achievement-18-about = Выиграйте 20 разных гонок
achievement-19 = Снасть в масть
achievement-19-about = Победите Кэла в рыбалке
achievement-20 = Умелые ручки
achievement-20-about = Пройдите одну из аркадных игр
achievement-21 = Путь к реабилитации
achievement-21-about = Завершите последнее задание Энди
achievement-22 = Нам понадобится лодка побольше
achievement-22-about = Завершите последнее задание Кентона
achievement-23 = Одинокий ездок
achievement-23-about = Завершите последнее задание Билли
achievement-24 = Чудаки и прочие незнакомцы
achievement-24-about = Завершите 8 цепочек заданий незнакомцев
achievement-25 = Спрос и предложение
achievement-25-about = Завершите последнее задание Рэнди
achievement-26 = Кручу-верчу!
achievement-26-about = Завершите последнее задание Тайрона
achievement-27 = Больше позитива
achievement-27-about = Помедитируйте во всех местах для медитации
achievement-28 = Честная игра
achievement-28-about = Добудьте уникального зверя для Брета
achievement-29 = Колоду не трожь
achievement-29-about = Соберите 3 набора коллекционных карточек
achievement-30 = Зондирование
achievement-30-about = Используйте WAiNK в 100 местах
achievement-31 = И напоследок
achievement-31-about = Выполните 50 испытаний
achievement-32 = Знойная парочка
achievement-32-about = Сбросьте вместе с напарником 4 звезды розыска
achievement-33 = Терапевтический шопинг
achievement-33-about = Ограбьте с напарником 3 магазина подряд, не теряя розыска
achievement-34 = Наметанный глаз
achievement-34-about = Отсканируйте 100 машин через WAiNK
achievement-35 = Скорострел
achievement-35-about = Уложите 5 врагов за одну боевую концентрацию
achievement-36 = Поймай меня, если сможешь
achievement-36-about = Взлетите на лайнере, угнанном в аэропорту
achievement-37 = С танками на ты
achievement-37-about = Уложите врагов из угнанного танка
achievement-38 = Невидимка
achievement-38-about = Ограбьте ювелирный магазин незаметно
achievement-39 = Обналичивание по максимуму
achievement-39-about = Ограбьте 5 банковских хранилищ и уйдите
achievement-40 = Классический блиц
achievement-40-about = Ограбьте инкассаторский фургон и уйдите
achievement-41 = Штат приятных эмоций
achievement-41-about = Исследуйте всю Леониду
achievement-42 = Борьба с вредителями
achievement-42-about = Ограбьте точку каждой из 9 банд
achievement-43 = В начале…
achievement-43-about = Выпейте коктейль на Оушен-Бич
achievement-44 = Капитальный ремонт
achievement-44-about = Выезжайте на синей Banshee через витрину автосалона
achievement-45 = Идем в боулинг
achievement-45-about = Ограбьте Kingpin Bowling и уйдите
achievement-46 = Личный рекорд
achievement-46-about = Доведите до предела силу Джейсона и Лусии
achievement-47 = Судите по делам
achievement-47-about = Совершите 500 поступков, меняющих криминальный профиль
achievement-48 = Просто не повезло
achievement-48-about = Повторите ограбление из пролога одной Лусией и уйдите пешком
achievement-49 = Истина где-то рядом
achievement-49-about = Узнайте, что появляется ночью за городом
achievement-50 = Кегли
achievement-50-about = Пните 10 прохожих с мотоцикла за 60 секунд
achievement-51 = Цент доллар бережет
achievement-51-about = Отмойте 250 000 $
achievement-52 = Транжира
achievement-52-about = Потратьте 100 000 $ в магазинах
achievement-53 = Коробочки
achievement-53-about = Купите все 8 гаражей
achievement-54 = Я скоро буду, ждите
achievement-54-about = Зарегистрируйте 10 машин в Scooter Bros.

## The launcher: the converted game files packed again

launcher-repack-title = Улучшение файлов игры
launcher-repack-intro = Преобразованные файлы игры переводятся в более новый вид, с которым игра может меньше подтормаживать.
launcher-repack-work = Перевод в более новый вид
launcher-repack-checking = Проверка файлов: в прошлый раз работа прервалась
launcher-repack-reclaiming = Освобождение места на диске
launcher-repack-getting-ready = Подготовка
launcher-repack-done = { $done } из { $total } ГБ
launcher-repack-time-left = Осталось около { $minutes } мин
launcher-repack-time-soon = Считаем оставшееся время
launcher-why-button = Почему так долго?
launcher-why-title = Почему это так долго
launcher-repack-why-work = Уже преобразованные текстуры и данные мира упаковываются заново в вид, который процессор быстрее открывает во время игры. Всё распаковывается, упаковывается и проверяется по частям: до 257 ГБ.
launcher-repack-why-once = Это нужно только один раз. Можно остановить, поиграть и продолжить позже. Другие программы замедляют работу; если дать больше процессора (выше), будет быстрее.
launcher-repack-keeps = Остановить можно в любой момент. Сделанное сохраняется, и играть можно, пока остальное не готово.
launcher-repack-offer = Преобразованные файлы игры можно перевести в более новый вид, с которым игра может меньше подтормаживать. Это займёт около { $minutes } мин.
launcher-repack-button = Улучшить файлы
launcher-repack-confirm = Нужно около { $needed } ГБ свободного места, а файлы вырастут примерно на { $grows } ГБ. Остановить можно в любой момент, а играть — не дожидаясь конца.
launcher-repack-start = Начать
launcher-repack-short = Преобразованные файлы игры можно перевести в более новый вид, но для этого нужно около { $needed } ГБ свободного места. На их диске { $free } ГБ.
launcher-repack-finished = Файлы игры переведены в более новый вид.
launcher-repack-stopped = Сделанное сохраняется, и можно играть. Кнопка ниже продолжит остальное.

## The launcher: why "Low video memory" is on or off

launcher-low-memory-on = Включено: у этой карты { $size } ГБ.
launcher-low-memory-off = Выключено: у этой карты { $size } ГБ.
launcher-low-memory-large = У этой карты { $size } ГБ. Если больше 8 ГБ, при первом запуске это выключено.
launcher-low-memory-small = У этой карты { $size } ГБ. Если 8 ГБ или меньше, при первом запуске это включено, кроме графики, встроенной в процессор.
launcher-low-memory-open = Следующий запуск игры включит это для карты с 8 ГБ или меньше. У этой карты { $size } ГБ.
launcher-low-memory-unknown = Не удалось прочитать объём памяти видеокарты.
