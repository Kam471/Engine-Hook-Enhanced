### EngineHook: Polski (pl). The source of every text is en.ftl; docs/translating.md says how
### this file is written, checked and tried. Not checked by a native speaker yet.

## Words used in many places

common-on = Wł.
common-off = Wył.
common-default = Domyślne
common-custom = Własne

## The interface language (this setting)

f10-interface-language = Język menu
f10-interface-language-about = Język tego menu

## F10: head, pages and the keys at the bottom

f10-tab-graphics = Grafika
f10-tab-advanced = Zaawansowane
f10-tab-display = Ekran
f10-tab-overlay = Nakładka
f10-tab-game = Gra
f10-tab-achievements = Osiągnięcia
f10-close = Zamknij
f10-warning = Eksperymentalne: te ustawienia mogą zawiesić grę, zepsuć obraz albo ją spowolnić. Zmieniaj po jednym.
f10-experimental = Eksperymentalne: sprawdzono tylko profil { $preset }
f10-experimental-now =
    { $count ->
        [0] Teraz: jak sprawdzony
        [one] Teraz: { $count } zmiana
        [few] Teraz: { $count } zmiany
        [many] Teraz: { $count } zmian
       *[other] Teraz: { $count } zmiany
    }
f10-tried-tested = Sprawdzone
f10-tried-experimental = Eksperyment
f10-tried-as = Jak { $preset }
f10-note-game = Te ustawienia mają pierwszeństwo przed tym, co pamięta zapis gry

f10-key-up-down = Góra Dół
f10-key-left-right = Lewo Prawo
f10-key-enter = Enter
f10-key-del = Del
f10-key-tab = Tab
f10-key-shift-up-down = Shift + Góra Dół
f10-key-esc = Esc
f10-does-choose = wybierz
f10-does-change = zmień
f10-does-default = domyślne
f10-does-next-page = następna strona
f10-does-next-group = następna grupa
f10-does-close = zamknij
f10-pad-dpad = Krzyżak
f10-pad-a = A, Krzyżyk
f10-pad-x = X, Kwadrat
f10-pad-shoulders = LB RB, L1 R1
f10-pad-triggers = LT RT, L2 R2
f10-pad-b = B, Kółko
f10-does-choose-change = wybierz, zmień
f10-does-press = naciśnij
f10-does-page = strona
f10-does-group = grupa
f10-saved-on-closing = Zapis przy zamknięciu

## F10: what a row shows

f10-mark-now = Od razu
f10-mark-pause = Krótka pauza
f10-mark-next-start = Następny start
f10-mark-not-used = Jeszcze nieużywane
f10-mark-locked = Zablokowane
f10-mark-no-effect = Brak efektu
f10-mark-not-available = Niedostępne
f10-mark-part-pause = Część po krótkiej pauzie
f10-mark-part-next-start = Część przy następnym starcie
f10-reset = Resetuj
f10-show = Pokaż
f10-hide = Ukryj
f10-default-is = Domyślnie: { $value }
f10-now-is = Teraz: { $value }
f10-go-to = Przejdź do: { $setting }
f10-risk-is = Ryzyko: { $risk }
f10-in-game-code = W kodzie gry: { $section }
f10-section-video = Wideo
f10-section-graphics = Grafika
f10-section-advanced-graphics = Grafika zaawansowana
f10-value-another = inna wartość
f10-value-not-read = jeszcze nie odczytano
f10-value-with-note = { $value } ({ $note })
f10-note-default = domyślne
f10-note-beyond = poza zakresem
f10-note-none = brak

f10-applies-now = Działa od razu
f10-applies-part-pause = Działa od razu, częściowo po krótkiej pauzie
f10-applies-part-next-start = Działa od razu, częściowo przy następnym uruchomieniu gry
f10-applies-pause = Działa po krótkiej pauzie: gra ustawia grafikę od nowa
f10-applies-next-start = Działa przy następnym uruchomieniu gry
f10-applies-not-used = Zapisane, ale ta wersja jeszcze tego nie używa

f10-only-with-fsr4 = Tylko z upscalerem FSR 4
f10-only-with-taa = Tylko z Temporal AA i bez upscalera
f10-only-with-first-person = Tylko z włączonym widokiem z pierwszej osoby
f10-no-shading-rate = Ta karta graficzna nie ma variable rate shading
f10-no-fsr4 = FSR 4 nie jest dostępne na tej karcie
f10-own-refused = Twój własny upscaler nie uruchomił się, zobacz log

## F10: buttons that are no setting

f10-give-back = Resetuj wszystkie ustawienia grafiki
f10-give-back-about = Każde ustawienie grafiki wraca do wartości domyślnej, także zaawansowane
f10-reset-advanced = Resetuj ustawienia zaawansowane
f10-reset-advanced-about = Ustawienia tej strony wracają do wartości domyślnych
f10-unsupported = Bez efektu lub niepewne
f10-unsupported-about = Czego gra nie czyta, co niepewne i co ustawia inny wiersz
f10-unsupported-count = Bez efektu lub niepewne ({ $count })
f10-unsupported-short = Bez efektu
f10-press-again = Naciśnij ponownie, aby to zrobić
f10-profile-note = Rozdzielczość i limit klatek zostają bez zmian
f10-preset-note = Eksperymentalne: główne poziomy obu stron

## F10: the line at the bottom when something went wrong

f10-status-file-unused = { $file }: { $error } (używane są wartości domyślne)
f10-status-line-unused = { $file }: { $error } (wiersz nieużywany)
f10-status-not-saved = nie zapisano: { $error }
f10-status-not-applied = Nie zastosowano: { $why } ({ $name })
f10-status-graphics-refused = nie zastosowano ustawień grafiki: { $name }
f10-status-hdr-changed = HDR ekranu się zmienił: gra uwzględni to przy następnym uruchomieniu
f10-scaling = Render { $render } -> Wyjście { $output } ({ $how })
f10-scaling-native = natywna
f10-scaling-by = { $name }, { $percent } %
f10-scaling-by-active = { $name }, { $percent } %; aktywny { $active }
f10-scaling-own = własny upscaler

## F10: the headings of the graphics settings

f10-group-audio = Dźwięk
f10-group-distances = Odległości i tekstury
f10-group-light = Światło i cienie
f10-group-water = Woda i odbicia
f10-group-people = Ludzie i kamera
f10-group-behaviour = SI i fizyka
f10-group-system = Karta i ekran
f10-group-screen-effects = Efekty ekranu

## F10: the port's own settings

f10-fps-cap = Limit klatek
f10-fps-cap-about = Najwięcej klatek na sekundę; Auto dopasowuje się do monitora
f10-fps-uncapped = Bez limitu
f10-present = Wyświetlanie
f10-present-about = Bez V-sync: najmniejsze opóźnienie; tearing na monitorze bez VRR
f10-present-without-vsync = Bez V-sync (VRR)
f10-present-vsync = V-sync
f10-output = Rozdzielczość wyjściowa
f10-output-about = Rozmiar obrazu, który widzisz; 5120 x 2880 wymaga upscalera
f10-upscaler = Upscaler
f10-upscaler-native = Wył. (natywna)
f10-upscaler-native-about = Bez upscalingu, do 3840 x 2160: renderowanie w rozdzielczości wyjściowej
f10-upscaler-rockstar = Rockstar (z gry)
f10-upscaler-rockstar-about = Własny upscaler TAA gry: scena w 2/3, TAA do wyjścia
f10-upscaler-fsr4-about = AMD FSR 4 zamiast TAA gry, w skali renderowania
f10-upscaler-own = Twój własny upscaler
f10-upscaler-own-about = Zainstalowany przez ciebie upscaler, zamiast TAA gry
f10-upscaler-own-model = Twój własny upscaler sam wybiera model: zostaw Auto
f10-render-scale = Skala renderowania
f10-render-scale-about = Część rozdzielczości wyjściowej, którą renderuje FSR 4; mniej to szybciej
f10-scale-native = 100 % (natywna)
f10-scale-game = 67 % (z gry)
f10-scale-100 = 100 %
f10-scale-77 = 77 % (Ultra jakość)
f10-scale-67 = 67 % (Jakość)
f10-scale-59 = 59 % (Zrównoważony)
f10-scale-50 = 50 % (Wydajność)
f10-fsr4-model = Model FSR 4
f10-fsr4-model-about = Auto pozwala AMD wybrać model pasujący do karty graficznej
f10-auto = Auto
f10-auto-amd = Auto (AMD)
f10-language = Język
f10-language-about = Język tekstów i menu gry
f10-language-auto = Auto (Windows)
f10-subtitles = Napisy
f10-subtitles-about = To, co mówią postacie, jako tekst
f10-anti-lag-about = Tylko AMD: mniejsze opóźnienie sterowania, gdy ogranicza karta graficzna
f10-first-person = Widok z pierwszej osoby
f10-first-person-about = Wł.: przełącza go klawisz, B, jeśli nie wybrano innego
f10-first-person-fov = Pole widzenia z pierwszej osoby
f10-first-person-fov-about = Jak szeroko widzisz na boki pieszo; lunety się nie zmieniają
f10-fov-game = Z gry
f10-fov-degrees = { $degrees } stopni
f10-perf-overlay = Nakładka wydajności
f10-perf-overlay-about = Kompaktowa: klatki na sekundę i czas. Pełna: także obciążenie i pamięć
f10-perf-compact = Kompaktowa
f10-perf-full = Pełna
f10-text-size = Rozmiar tekstu
f10-text-size-about = Rozmiar nakładki wydajności i menu
f10-size-small = Mały
f10-size-medium = Średni
f10-size-large = Duży
f10-preset = Wszystkie poziomy jakości
f10-preset-about = Eksperymentalne: główne poziomy obu stron
f10-profile = Profil konsoli
f10-profile-about = Grafika jak na tej konsoli; rozdzielczość i limit klatek zostają
f10-low-memory = Mało pamięci wideo
f10-low-memory-about = Dla kart 8 GB: prostsze cienie lamp i lustra, mniej VRAM
f10-texture-detail = Szczegółowość tekstur
f10-texture-detail-about = Niżej: tekstury szybciej tracą ostrość z odległością, mniej VRAM
f10-grass-distance = Odległość trawy
f10-grass-distance-about = Gdzie kończy się trawa
f10-world-distances = Teren i otoczenie
f10-world-distances-about = Gdzie teren i otoczenie przechodzą w prostsze modele

f10-effect-depth-of-field = Głębia ostrości
f10-effect-depth-of-field-about = Rozmycie tego, co poza ostrością, także w przerywnikach
f10-effect-vignette = Winieta
f10-effect-vignette-about = Ciemniejsze rogi przez cały czas
f10-effect-dark-edges = Ciemne krawędzie ekranu
f10-effect-dark-edges-about = Ciemny gradient wzdłuż krawędzi, oprócz winiety
f10-effect-heat-haze = Falowanie gorąca
f10-effect-heat-haze-about = Powietrze drgające nad gorącem; mgła i światło zostają
f10-effect-aim-vignette = Winieta przy celowaniu
f10-effect-aim-vignette-about = Ciemniejsze rogi przy celowaniu lub szybkim ruchu

## F10: values of the game's graphics settings

f10-level-low = Niski
f10-level-medium = Średni
f10-level-high = Wysoki
f10-level-ultra = Ultra
f10-value-reduced = Obniżony
f10-value-full = Pełny
f10-value-half = Połowa
f10-value-between = Pośrednio
f10-value-quarter = Ćwierć
f10-value-eighth = Jedna ósma
f10-value-normal = Normalny
f10-value-double = Podwójny

## F10: why a row of the game's settings is not an ordinary one

f10-state-unread = Nie znaleziono efektu: nic w grze tego nie odczytuje

f10-cost-gpu = Wyżej: więcej czasu GPU
f10-cost-memory = Wyżej: więcej pamięci wideo
f10-cost-both = Wyżej: więcej czasu GPU i pamięci wideo
f10-cost-processor = Niżej: mniej pracy dla procesora
f10-cost-on-gpu = Włączone kosztuje czas GPU

## F10: the game's graphics settings: the help of those that show only in some scenes or have fewer levels.
## The names of the settings, and the other helps, are still English.

f10-knob-hair-about = Pasma włosów; widać przy dużej ilości włosów z bliska
f10-knob-tessellation-about = Rzeźba nierównego gruntu i ścian; widać z bliska
f10-knob-decals-about = Z jakiej odległości pojawiają się nowe ślady, np. po kulach
f10-knob-terrain-about = Ostrość gruntu; widać przy szybkim ruchu
f10-knob-trees-about = Drzewa na wietrze i w odbiciach; widać w ruchu
f10-knob-planar-reflections-about = Jakość luster; widać tylko, gdy lustro jest w kadrze
f10-knob-hair-simulation-about = Ruch włosów; widać tylko, gdy się poruszają
f10-knob-alpha-transmission-about = Światło przez liście; Niski pomija je na małych rzeczach
f10-knob-grass-sun-occlusion-about = Cienie trawy; Niski ich nie ma
f10-knob-texture-upgrades-about = Tylko szybkość: ile tekstur wyostrza się w jednej klatce
f10-knob-screen-space-sun-about = Cienie kontaktowe na ludziach w słońcu, od 0 do 1
f10-knob-height-map-sun-about = Cienie na odległym terenie; widać przy niskim słońcu, od 0 do 1
f10-knob-damage-models-about = Modele uszkodzonych rzeczy; widać tylko na uszkodzeniach
f10-knob-decoration-size-about = Ostrość tatuaży i krwi na ludziach; widać z bliska
f10-knob-motion-blur-about = Rozmycie szybkiego ruchu; brak, gdy nic się nie rusza
f10-knob-motion-blur-limit-about = Najdłuższe rozmycie; wymaga Motion blur i ruchu
f10-knob-motion-blur-strength-about = Siła rozmycia; wymaga Motion blur i ruchu
f10-knob-rt-far-lights-about = Cienie RT dalekich lamp, nocą; wymaga RT sun powyżej Niski
f10-knob-rt-moving-things-about = Ruchome rzeczy w cieniach RT lamp, nocą; RT pozostaje włączone
f10-knob-sharpening-about = Wyostrzanie gry; działa tylko z Temporal AA i bez upscalera
f10-knob-hd-vehicles-about = Pojazdy w pobliżu z pełnymi detalami
f10-knob-physics-about = Niski i Średni to prostsza fizyka; obraz się nie zmienia
f10-knob-reflections-about = Mapy odbić: Niski 128 px, Wysoki 256 px

## The achievements' grades, and what stands in the place of a hidden one until it is unlocked

achievement-grade-platinum = Platyna
achievement-grade-gold = Złoto
achievement-grade-silver = Srebro
achievement-grade-bronze = Brąz
achievement-hidden = Ukryte osiągnięcie
achievement-hidden-about = Widoczne po odblokowaniu

f10-achievements-show = Pokaż ukryte osiągnięcia
f10-achievements-show-about = Także nazwy ukrytych, których jeszcze nie masz, i co trzeba zrobić
f10-achievements-show-ask = Zdradzają części fabuły, zanim je zagrasz. Naciśnij ponownie, aby je pokazać
f10-achievements-cover = Zakryj ukryte osiągnięcia
f10-achievements-cover-about = Znów zakrywa nazwy tych, których jeszcze nie masz, i co trzeba zrobić
f10-achievements-count = Odblokowane: { $unlocked } z { $all } · { $score } z { $most } G
f10-achievements-not-kept = Osiągnięcia nie są teraz zapisywane: powód jest w logu
f10-achievement-unlocked = Odblokowane { $day }
f10-achievement-found = W zapisie gry { $day }
f10-achievement-locked = Zablokowane

## The game's achievements: the names are the game's own ones, what to do is in our words

achievement-1000 = Vice ma swoją cenę!
achievement-1000-about = Odblokuj wszystkie pozostałe
achievement-1 = Raj na ziemi
achievement-1-about = Ukończ misję „Łowienie okazji”
achievement-2 = Raj utracony
achievement-2-about = Ukończ 1. rozdział historii
achievement-3 = C**e, dupa, hajs z towaru
achievement-3-about = Ukończ 2. rozdział historii
achievement-4 = Vice City, skarbie!
achievement-4-about = Ukończ 3. rozdział historii
achievement-5 = Na szczycie świata
achievement-5-about = Ukończ 4. rozdział historii
achievement-6 = Trzeba wiedzieć, kiedy odpuścić
achievement-6-about = Ukończ ostatnią misję historii
achievement-7 = Zaufanie
achievement-7-about = Ukończ misję „Wypad na śniadanie”
achievement-8 = Rozbić bank
achievement-8-about = Ukończ misję „Napad na kartel”
achievement-9 = Sprawy rodzinne
achievement-9-about = Ukończ misję „Dziecinna zabawa”
achievement-10 = DWNPLASK
achievement-10-about = Ukończ misję „Gwiazdy wieczoru”
achievement-11 = Porwanie siłowe
achievement-11-about = Ukończ misję „Nalot na LMVC”
achievement-12 = Burza śnieżna
achievement-12-about = Ukończ misję „Operacja Dzika Chwała”
achievement-13 = Długa droga
achievement-13-about = Osiągnij 100% ukończenia
achievement-14 = Karkołomne wyczyny
achievement-14-about = Wykonaj 250 wyczynów
achievement-15 = Wszechstronność
achievement-15-about = Wypróbuj wszystkie 9 rodzajów aktywności
achievement-16 = Strzelec konkursowy
achievement-16-about = Zdobądź 42 złote medale na strzelnicach
achievement-17 = Top Fun
achievement-17-about = Wygraj wyścig dronów w każdym z 14 miejsc
achievement-18 = Zgarniaj kasę, nie pochwały
achievement-18-about = Wygraj 20 różnych wyścigów
achievement-19 = Zanętę na zachętę
achievement-19-about = Pokonaj Cala w łowieniu ryb
achievement-20 = Szarpanie drążka
achievement-20-about = Przejdź jedną z gier na automacie
achievement-21 = Droga do resocjalizacji
achievement-21-about = Ukończ ostatnią misję Andy
achievement-22 = To nie był żaden wypadek
achievement-22-about = Ukończ ostatnią misję Kentona
achievement-23 = Samotny jeździec
achievement-23-about = Ukończ ostatnią misję Billy'ego
achievement-24 = Nieznajomi i dziwacy
achievement-24-about = Ukończ 8 serii misji nieznajomych
achievement-25 = Popyt i podaż
achievement-25-about = Ukończ ostatnią misję Randy'ego
achievement-26 = To se wypierz!
achievement-26-about = Ukończ ostatnią misję Tyrone'a
achievement-27 = Pozytywne nastawienie
achievement-27-about = Medytuj we wszystkich miejscach medytacji
achievement-28 = Zwierzyna łowna
achievement-28-about = Upoluj wyjątkowe zwierzę dla Breta
achievement-29 = Wara od mojej talii
achievement-29-about = Zbierz 3 komplety kart kolekcjonerskich
achievement-30 = Cuda WiANKi
achievement-30-about = Użyj WAiNK w 100 miejscach
achievement-31 = Jeszcze jedno
achievement-31-about = Ukończ 50 wyzwań
achievement-32 = Popularna para
achievement-32-about = Zgub z partnerem pościg o poziomie 4 gwiazdek
achievement-33 = Terapia zakupowa
achievement-33-about = Obrabuj z partnerem 3 sklepy z rzędu, będąc poszukiwanym
achievement-34 = Fura pojazdów
achievement-34-about = Zeskanuj 100 pojazdów w WAiNK
achievement-35 = Rewolwerowiec
achievement-35-about = Pokonaj 5 wrogów podczas jednego skupienia bojowego
achievement-36 = Złap mnie, jeśli potrafisz
achievement-36-about = Wystartuj samolotem pasażerskim skradzionym z lotniska
achievement-37 = Jedzie mi tu czołg
achievement-37-about = Pokonaj wrogów ze skradzionego czołgu
achievement-38 = Przyczajka
achievement-38-about = Obrabuj jubilera i nie daj się zauważyć
achievement-39 = Zerowanie konta
achievement-39-about = Obrabuj 5 skarbców bankowych i ucieknij
achievement-40 = Klasyczna szybka robota
achievement-40-about = Obrabuj furgonetkę opancerzoną i ucieknij
achievement-41 = Stan Dobrej Zabawy
achievement-41-about = Zwiedź całą Leonidę
achievement-42 = Zwalczanie szkodników
achievement-42-about = Obrabuj kryjówkę każdego z 9 gangów
achievement-43 = Początek…
achievement-43-about = Wypij koktajl na Ocean Beach
achievement-44 = Klasyczne przestępstwo
achievement-44-about = Wyjedź niebieskim Banshee przez witrynę salonu
achievement-45 = Chodźmy na kręgle
achievement-45-about = Obrabuj Kingpin Bowling i ucieknij
achievement-46 = Rekord osobisty
achievement-46-about = Zwiększ do maksimum siłę Jasona i Lucii
achievement-47 = Czyny, nie słowa
achievement-47-about = Zrób 500 rzeczy, które zmieniają profil przestępcy
achievement-48 = Bo miałam pecha
achievement-48-about = Powtórz napad z prologu samą Lucią i ucieknij pieszo
achievement-49 = Prawda gdzieś tam jest
achievement-49-about = Zobacz, co pojawia się nocą na prowincji
achievement-50 = Kręgle
achievement-50-about = Kopnij 10 przechodniów z motocykla w 60 sekund
achievement-51 = Ułamek zysków
achievement-51-about = Wypierz 250 000 $
achievement-52 = Trzeba sobie dogadzać
achievement-52-about = Wydaj 100 000 $ w sklepach
achievement-53 = Pudełeczka
achievement-53-about = Miej wszystkie 8 garaży
achievement-54 = Pod ręką
achievement-54-about = Zarejestruj 10 pojazdów w Scooter Bros.

## The launcher: the converted game files packed again

launcher-repack-title = Ulepszanie plików gry
launcher-repack-intro = Przekonwertowane pliki gry są zapisywane w nowszej postaci, która może zmniejszyć przycięcia gry.
launcher-repack-work = Konwersja do nowszej postaci
launcher-repack-checking = Sprawdzanie plików: ostatnim razem praca została przerwana
launcher-repack-reclaiming = Zwalnianie miejsca na dysku
launcher-repack-getting-ready = Przygotowanie
launcher-repack-done = { $done } z { $total } GB
launcher-repack-time-left = Zostało około { $minutes } min
launcher-repack-time-soon = Obliczanie pozostałego czasu
launcher-why-button = Dlaczego to tyle trwa?
launcher-why-title = Dlaczego to tyle trwa
launcher-repack-why-work = Przekonwertowane już tekstury i dane świata są pakowane ponownie do postaci, którą procesor szybciej otwiera podczas gry. Wszystko jest rozpakowywane, pakowane i sprawdzane kawałek po kawałku: do około 257 GB.
launcher-repack-why-once = Dzieje się to tylko raz. Możesz zatrzymać, zagrać i dokończyć później. Inne programy to spowalniają; więcej procesora, powyżej, przyspiesza.
launcher-repack-keeps = Możesz zatrzymać w każdej chwili. To, co gotowe, zostaje, a grać możesz, zanim reszta się skończy.
launcher-repack-offer = Przekonwertowane pliki gry można zapisać w nowszej postaci, która może zmniejszyć przycięcia gry. Zajmie to około { $minutes } min.
launcher-repack-button = Ulepsz pliki
launcher-repack-confirm = Potrzeba około { $needed } GB wolnego miejsca, a pliki urosną o około { $grows } GB. Możesz zatrzymać w każdej chwili i grać przed końcem.
launcher-repack-start = Rozpocznij
launcher-repack-short = Przekonwertowane pliki gry można zapisać w nowszej postaci, ale potrzeba około { $needed } GB wolnego miejsca. Ich dysk ma { $free } GB.
launcher-repack-finished = Pliki gry mają już nowszą postać.
launcher-repack-stopped = To, co gotowe, zostaje i możesz grać. Przycisk poniżej kontynuuje resztę.

## The launcher: why "Low video memory" is on or off

launcher-low-memory-on = Włączone: ta karta ma { $size } GB.
launcher-low-memory-off = Wyłączone: ta karta ma { $size } GB.
launcher-low-memory-large = Ta karta ma { $size } GB. Powyżej 8 GB przy pierwszym uruchomieniu jest wyłączone.
launcher-low-memory-small = Ta karta ma { $size } GB. Przy 8 GB lub mniej jest włączone przy pierwszym uruchomieniu, chyba że grafika jest wbudowana w procesor.
launcher-low-memory-open = Następne uruchomienie gry włączy to dla karty z 8 GB lub mniej. Ta karta ma { $size } GB.
launcher-low-memory-unknown = Nie udało się odczytać pamięci karty graficznej.
