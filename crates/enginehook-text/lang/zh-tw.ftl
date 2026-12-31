### EngineHook: 繁體中文 (zh-tw). The source of every text is en.ftl; docs/translating.md says how
### this file is written, checked and tried. Not checked by a native speaker yet.

## Words used in many places

common-on = 開
common-off = 關
common-default = 預設
common-custom = 自訂

## The interface language (this setting)

f10-interface-language = 選單語言
f10-interface-language-about = 此選單的語言

## F10: head, pages and the keys at the bottom

f10-tab-graphics = 圖形
f10-tab-advanced = 進階
f10-tab-display = 顯示
f10-tab-overlay = 疊加層
f10-tab-game = 遊戲
f10-tab-achievements = 成就
f10-close = 關閉
f10-warning = 實驗性：這些設定可能導致遊戲當機、畫面異常或變慢。請一次只改一項。
f10-experimental = 實驗性：僅測試過 { $preset } 設定檔
f10-experimental-now =
    { $count ->
        [0] 目前：與測試一致
       *[other] 目前：{ $count } 項不同
    }
f10-tried-tested = 已測試
f10-tried-experimental = 實驗性
f10-tried-as = 同 { $preset }
f10-note-game = 這些設定優先於存檔中記住的設定

f10-key-up-down = 上 下
f10-key-left-right = 左 右
f10-key-enter = Enter
f10-key-del = Del
f10-key-tab = Tab
f10-key-shift-up-down = Shift + 上 下
f10-key-esc = Esc
f10-does-choose = 選擇
f10-does-change = 變更
f10-does-default = 預設
f10-does-next-page = 下一頁
f10-does-next-group = 下一組
f10-does-close = 關閉
f10-pad-dpad = 方向鍵
f10-pad-a = A, ×
f10-pad-x = X, □
f10-pad-shoulders = LB RB, L1 R1
f10-pad-triggers = LT RT, L2 R2
f10-pad-b = B, ○
f10-does-choose-change = 選擇、變更
f10-does-press = 按下
f10-does-page = 換頁
f10-does-group = 分組
f10-saved-on-closing = 關閉時儲存

## F10: what a row shows

f10-mark-now = 立即
f10-mark-pause = 短暫停頓
f10-mark-next-start = 下次啟動
f10-mark-not-used = 尚未使用
f10-mark-locked = 已鎖定
f10-mark-no-effect = 無效果
f10-mark-not-available = 無法使用
f10-mark-part-pause = 部分在短暫停頓後
f10-mark-part-next-start = 部分在下次啟動時
f10-reset = 重設
f10-show = 顯示
f10-hide = 隱藏
f10-default-is = 預設：{ $value }
f10-now-is = 目前：{ $value }
f10-go-to = 前往 { $setting }
f10-risk-is = 風險：{ $risk }
f10-in-game-code = 遊戲程式碼中：{ $section }
f10-section-video = 視訊
f10-section-graphics = 圖形
f10-section-advanced-graphics = 進階圖形
f10-value-another = 其他值
f10-value-not-read = 尚未讀取
f10-value-with-note = { $value }（{ $note }）
f10-note-default = 預設
f10-note-beyond = 超出範圍
f10-note-none = 無

f10-applies-now = 立即生效
f10-applies-part-pause = 立即生效，部分在短暫停頓後生效
f10-applies-part-next-start = 立即生效，部分在下次啟動遊戲時生效
f10-applies-pause = 短暫停頓後生效：遊戲會重新設定圖形
f10-applies-next-start = 下次啟動遊戲時生效
f10-applies-not-used = 已儲存，但此版本尚未使用

f10-only-with-fsr4 = 僅限 FSR 4 升頻
f10-only-with-taa = 僅限有 Temporal AA 且無升頻時
f10-only-with-first-person = 僅在開啟第一人稱視角時
f10-no-shading-rate = 此顯示卡不支援 variable rate shading
f10-no-fsr4 = 此顯示卡無法使用 FSR 4
f10-own-refused = 你自己的升頻元件未能啟動，請查看記錄

## F10: buttons that are no setting

f10-give-back = 重設所有圖形設定
f10-give-back-about = 所有圖形設定恢復預設值，包含進階設定
f10-reset-advanced = 重設進階設定
f10-reset-advanced-about = 本頁設定恢復預設值
f10-unsupported = 無效果或存疑
f10-unsupported-about = 遊戲不讀取的、存疑的，以及由其他列決定的
f10-unsupported-count = 無效果或存疑 ({ $count })
f10-unsupported-short = 無效果
f10-press-again = 再按一次以執行
f10-profile-note = 解析度與幀數上限維持不變
f10-preset-note = 實驗性：兩頁的主要品質等級

## F10: the line at the bottom when something went wrong

f10-status-file-unused = { $file }：{ $error }（正在使用預設值）
f10-status-line-unused = { $file }：{ $error }（該行未使用）
f10-status-not-saved = 未儲存：{ $error }
f10-status-not-applied = 未套用：{ $why }（{ $name }）
f10-status-graphics-refused = 圖形設定未套用：{ $name }
f10-status-hdr-changed = 螢幕的 HDR 已改變：遊戲下次啟動時生效
f10-scaling = 渲染 { $render } -> 輸出 { $output }（{ $how }）
f10-scaling-native = 原生
f10-scaling-by = { $name }，{ $percent } %
f10-scaling-by-active = { $name }，{ $percent } %；目前 { $active }
f10-scaling-own = 自備的升頻器

## F10: the headings of the graphics settings

f10-group-audio = 音訊
f10-group-distances = 距離與材質
f10-group-light = 光照與陰影
f10-group-water = 水與反射
f10-group-people = 人物與鏡頭
f10-group-behaviour = AI 與物理
f10-group-system = 顯示卡與螢幕
f10-group-screen-effects = 畫面效果

## F10: the port's own settings

f10-fps-cap = 幀數上限
f10-fps-cap-about = 每秒最多幀數；自動跟隨螢幕
f10-fps-uncapped = 不限制
f10-present = 呈現
f10-present-about = 無 V-sync：延遲最低；沒有 VRR 的螢幕上畫面會撕裂
f10-present-without-vsync = 無 V-sync (VRR)
f10-present-vsync = V-sync
f10-output = 輸出解析度
f10-output-about = 你看到的畫面大小；5120 x 2880 需要升頻
f10-upscaler = 升頻
f10-upscaler-native = 關（原生）
f10-upscaler-native-about = 不使用升頻，最高 3840 x 2160：以輸出解析度算圖
f10-upscaler-rockstar = Rockstar（遊戲內建）
f10-upscaler-rockstar-about = 遊戲內建的 TAA 升頻：場景為 2/3，由 TAA 放大到輸出
f10-upscaler-fsr4-about = 以 AMD FSR 4 取代遊戲的 TAA，依算圖比例運作
f10-upscaler-own = 你自己的升頻元件
f10-upscaler-own-about = 以你安裝的升頻元件取代遊戲的 TAA
f10-upscaler-own-model = 你自己的升頻元件會自行選擇模型：請維持自動
f10-render-scale = 算圖比例
f10-render-scale-about = FSR 4 算圖的輸出解析度比例；越低越快
f10-scale-native = 100 %（原生）
f10-scale-game = 67 %（遊戲內建）
f10-scale-100 = 100 %
f10-scale-77 = 77 %（超高品質）
f10-scale-67 = 67 %（品質）
f10-scale-59 = 59 %（平衡）
f10-scale-50 = 50 %（效能）
f10-fsr4-model = FSR 4 模型
f10-fsr4-model-about = 自動由 AMD 選擇適合顯示卡的模型
f10-auto = 自動
f10-auto-amd = 自動（AMD）
f10-language = 語言
f10-language-about = 遊戲文字與選單的語言
f10-language-auto = 自動（Windows）
f10-subtitles = 字幕
f10-subtitles-about = 以文字顯示角色說的話
f10-anti-lag-about = 僅限 AMD：顯示卡成為瓶頸時降低輸入延遲
f10-first-person = 第一人稱視角
f10-first-person-about = 開：以按鍵切換，未另選按鍵時為 B
f10-first-person-fov = 第一人稱視野
f10-first-person-fov-about = 步行時左右能看到多寬；瞄準鏡不變
f10-fov-game = 遊戲內建
f10-fov-degrees = { $degrees } 度
f10-perf-overlay = 效能疊加層
f10-perf-overlay-about = 精簡：幀率與幀時間。完整：還有負載與記憶體
f10-perf-compact = 精簡
f10-perf-full = 完整
f10-text-size = 文字大小
f10-text-size-about = 效能疊加層與選單的大小
f10-size-small = 小
f10-size-medium = 中
f10-size-large = 大
f10-preset = 所有品質等級
f10-preset-about = 實驗性：兩頁的主要品質等級
f10-profile = 主機設定檔
f10-profile-about = 與該主機相同的圖形；解析度與幀數上限維持不變
f10-low-memory = 顯示記憶體較少
f10-low-memory-about = 適合 8 GB 顯示卡：燈光陰影和鏡子較粗糙，節省 VRAM
f10-texture-detail = 材質細節
f10-texture-detail-about = 調低後，材質會在更近的距離開始變模糊，並節省 VRAM
f10-grass-distance = 草地距離
f10-grass-distance-about = 草地在多遠處結束
f10-world-distances = 地面與周圍
f10-world-distances-about = 地面與周圍換成簡單模型的距離

f10-effect-depth-of-field = 景深
f10-effect-depth-of-field-about = 模糊焦外的景物，過場動畫中也生效
f10-effect-vignette = 暗角
f10-effect-vignette-about = 四角始終較暗
f10-effect-dark-edges = 畫面邊緣變暗
f10-effect-dark-edges-about = 沿邊緣的暗色漸層，獨立於暗角
f10-effect-heat-haze = 熱浪扭曲
f10-effect-heat-haze-about = 熱源上方晃動的空氣；霧與光保留
f10-effect-aim-vignette = 瞄準暗角
f10-effect-aim-vignette-about = 瞄準或高速移動時四角變暗

## F10: values of the game's graphics settings

f10-level-low = 低
f10-level-medium = 中
f10-level-high = 高
f10-level-ultra = 超高
f10-value-reduced = 降低
f10-value-full = 全尺寸
f10-value-half = 一半
f10-value-between = 居中
f10-value-quarter = 四分之一
f10-value-eighth = 八分之一
f10-value-normal = 正常
f10-value-double = 兩倍

## F10: why a row of the game's settings is not an ordinary one

f10-state-unread = 未發現效果：遊戲從不讀取它

f10-cost-gpu = 越高，GPU 耗時越多
f10-cost-memory = 越高，占用顯示記憶體越多
f10-cost-both = 越高，GPU 耗時和顯示記憶體占用越多
f10-cost-processor = 越低，處理器負擔越小
f10-cost-on-gpu = 開啟會占用 GPU 時間

## F10: the game's graphics settings: the help of those that show only in some scenes or have fewer levels.
## The names of the settings, and the other helps, are still English.

f10-knob-hair-about = 髮絲；近處頭髮多時可見
f10-knob-tessellation-about = 粗糙地面和牆面的起伏；近處可見
f10-knob-decals-about = 彈孔等新痕跡出現的距離
f10-knob-terrain-about = 地面的清晰度；快速移動時可見
f10-knob-trees-about = 風中和反射中的樹木；移動時可見
f10-knob-planar-reflections-about = 鏡子的品質；畫面中有鏡子時才可見
f10-knob-hair-simulation-about = 頭髮的動態；頭髮動時才可見
f10-knob-alpha-transmission-about = 透過樹葉的光；低檔在小物體上省略
f10-knob-grass-sun-occlusion-about = 草的陰影；低檔沒有
f10-knob-texture-upgrades-about = 只影響速度：一幀內變清晰的紋理數
f10-knob-screen-space-sun-about = 陽光下人物的接觸陰影，0 到 1
f10-knob-height-map-sun-about = 遠處地面的陰影；太陽較低時可見，0 到 1
f10-knob-damage-models-about = 受損物體的模型；只在損壞處可見
f10-knob-decoration-size-about = 人物刺青和血跡的清晰度；近處可見
f10-knob-motion-blur-about = 快速動作的模糊；沒有動作就沒有
f10-knob-motion-blur-limit-about = 最長的模糊；需要 Motion blur 和動作
f10-knob-motion-blur-strength-about = 模糊的強度；需要 Motion blur 和動作
f10-knob-rt-far-lights-about = 夜間遠處路燈的 RT 陰影；需要 RT sun 高於低
f10-knob-rt-moving-things-about = 夜間燈光 RT 陰影中的移動物體；RT 保持開啟
f10-knob-sharpening-about = 遊戲內建；僅在有 Temporal AA 且無升頻時生效
f10-knob-hd-vehicles-about = 近處車輛以完整細節顯示
f10-knob-physics-about = 低檔和中檔的物理更簡單；畫面不變
f10-knob-reflections-about = 反射貼圖：低 128 px，高 256 px

## The achievements' grades, and what stands in the place of a hidden one until it is unlocked

achievement-grade-platinum = 白金
achievement-grade-gold = 金
achievement-grade-silver = 銀
achievement-grade-bronze = 銅
achievement-hidden = 隱藏成就
achievement-hidden-about = 解鎖後顯示

f10-achievements-show = 顯示隱藏成就
f10-achievements-show-about = 也顯示尚未解鎖的隱藏成就的名稱和條件
f10-achievements-show-ask = 它們會提前透露部分劇情。再按一次即可顯示
f10-achievements-cover = 遮住隱藏成就
f10-achievements-cover-about = 重新遮住尚未解鎖的隱藏成就的名稱和條件
f10-achievements-count = 已解鎖 { $unlocked } / { $all } · { $score } / { $most } G
f10-achievements-not-kept = 目前未儲存成就：原因見記錄檔
f10-achievement-unlocked = { $day } 解鎖
f10-achievement-found = { $day } 見於存檔
f10-achievement-locked = 未解鎖

## The game's achievements: the names are the game's own ones, what to do is in our words

achievement-1000 = 罪有應得！
achievement-1000-about = 解鎖其他所有成就
achievement-1 = 宛如樂園
achievement-1-about = 完成任務「出門獵魚」
achievement-2 = 失樂園
achievement-2-about = 完成故事第1章
achievement-3 = 女乃子、屁股、毒品錢
achievement-3-about = 完成故事第2章
achievement-4 = 罪惡市，寶貝！
achievement-4-about = 完成故事第3章
achievement-5 = 媽呀，世界頂級
achievement-5-about = 完成故事第4章
achievement-6 = 你該知道何時放手
achievement-6-about = 完成故事的最後一個任務
achievement-7 = 互相信任
achievement-7-about = 完成任務「早餐任務」
achievement-8 = 突破財庫
achievement-8-about = 完成任務「搶劫販毒集團」
achievement-9 = 凡人瑣事
achievement-9-about = 完成任務「輕兒易舉」
achievement-10 = 霹靂淡出
achievement-10-about = 完成任務「壓軸大咖」
achievement-11 = 劫肌
achievement-11-about = 完成任務「罪惡機場交鋒」
achievement-12 = 白色風暴
achievement-12-about = 完成任務「野性榮耀行動」
achievement-13 = 漫漫長路
achievement-13-about = 達到100%完成度
achievement-14 = 炫炮特技
achievement-14-about = 完成250次特技
achievement-15 = 博而不精
achievement-15-about = 體驗全部9種活動
achievement-16 = 射擊大師
achievement-16-about = 在靶場贏得42面金牌
achievement-17 = 頂趣
achievement-17-about = 在14個地點各贏一場無人機競速
achievement-18 = 只賺錢，不求名
achievement-18-about = 贏得20場不同的競速
achievement-19 = 我釣超大
achievement-19-about = 在釣魚比賽中贏過卡爾
achievement-20 = 搖桿達人
achievement-20-about = 打通一款街機遊戲
achievement-21 = 戒斷之路
achievement-21-about = 完成安蒂的最後一個任務
achievement-22 = 這不是船難
achievement-22-about = 完成肯頓的最後一個任務
achievement-23 = 獨行騎士
achievement-23-about = 完成比利的最後一個任務
achievement-24 = 陌生人和怪咖
achievement-24-about = 完成8條陌生人任務線
achievement-25 = 供需法則
achievement-25-about = 完成蘭迪的最後一個任務
achievement-26 = 轉飛天！
achievement-26-about = 完成泰朗的最後一個任務
achievement-27 = 正向心態
achievement-27-about = 在所有冥想點冥想
achievement-28 = 公平競爭
achievement-28-about = 為布列特獵取一隻獨特的動物
achievement-29 = 別碰我牌組
achievement-29-about = 集齊3套收藏卡
achievement-30 = 你這望尻之徒！
achievement-30-about = 在100個地點使用WAiNK
achievement-31 = 最後一件事
achievement-31-about = 完成50項挑戰
achievement-32 = 火熱交融
achievement-32-about = 與搭檔一起擺脫4星通緝
achievement-33 = 購物療癒
achievement-33-about = 被通緝時與搭檔連搶3家商店
achievement-34 = 坐好坐滿
achievement-34-about = 用WAiNK掃描100輛載具
achievement-35 = 神槍手
achievement-35-about = 在一次戰鬥專注中擊倒5名敵人
achievement-36 = 神鬼交鋒
achievement-36-about = 駕駛從機場偷來的客機起飛
achievement-37 = 坦克挑戰
achievement-37-about = 用偷來的戰車擊倒敵人
achievement-38 = 來無影去無蹤
achievement-38-about = 不被發現地搶劫一家珠寶店
achievement-39 = 極限提款
achievement-39-about = 搶劫5座銀行金庫並逃脫
achievement-40 = 經典的突襲戰
achievement-40-about = 搶劫一輛運鈔車並逃脫
achievement-41 = 享樂之州
achievement-41-about = 探索整個雷歐奈達
achievement-42 = 清除害蟲
achievement-42-about = 搶劫9個幫派各一處據點
achievement-43 = 最初之時……
achievement-43-about = 在海洋沙灘喝一杯雞尾酒
achievement-44 = 輕鬆犯罪
achievement-44-about = 駕駛藍色Banshee衝出車行櫥窗
achievement-45 = 去打保齡球啊
achievement-45-about = 搶劫Kingpin Bowling並逃脫
achievement-46 = 個人紀錄
achievement-46-about = 把傑森和露西亞的力量都練到最高
achievement-47 = 行動勝於言辭
achievement-47-about = 做500件影響犯罪側寫的事
achievement-48 = 因為倒楣吧
achievement-48-about = 只用露西亞重做序章的搶劫並徒步逃脫
achievement-49 = 真相就在眼前
achievement-49-about = 看看夜裡鄉間會出現什麼
achievement-50 = 保齡球瓶
achievement-50-about = 60秒內騎著摩托車踢中10名行人
achievement-51 = 低價洗錢
achievement-51-about = 洗錢$250,000
achievement-52 = 犒賞自己
achievement-52-about = 在商店花費$100,000
achievement-53 = 小盒子大亨
achievement-53-about = 擁有全部8座車庫
achievement-54 = 現在當班的
achievement-54-about = 在Scooter Bros.登記10輛載具

## The launcher: the converted game files packed again

launcher-repack-title = 改善遊戲檔案
launcher-repack-intro = 將已轉換的遊戲檔案改為較新的格式，可能減少遊戲卡頓。
launcher-repack-work = 正在轉換為較新的格式
launcher-repack-checking = 正在檢查檔案：上次執行中斷了
launcher-repack-reclaiming = 正在釋放磁碟空間
launcher-repack-getting-ready = 正在準備
launcher-repack-done = { $done } / { $total } GB
launcher-repack-time-left = 大約還剩 { $minutes } 分鐘
launcher-repack-time-soon = 正在計算剩餘時間
launcher-why-button = 為什麼要這麼久？
launcher-why-title = 為什麼需要這麼久
launcher-repack-why-work = 已轉換的紋理和世界資料會重新壓縮成處理器在遊戲中能更快開啟的格式。所有資料都要逐塊解壓、重新壓縮並檢查，最多約 257 GB。
launcher-repack-why-once = 只需進行一次。可以停止、玩遊戲，之後再繼續。其他程式會拖慢速度；在上方分配更多處理器會更快。
launcher-repack-keeps = 可以隨時停止。已完成的部分會保留，未全部完成也可以玩遊戲。
launcher-repack-offer = 已轉換的遊戲檔案可以改為較新的格式，可能減少遊戲卡頓。大約需要 { $minutes } 分鐘。
launcher-repack-button = 改善檔案
launcher-repack-confirm = 大約需要 { $needed } GB 可用空間，檔案會增大約 { $grows } GB。可以隨時停止，未完成也可以玩遊戲。
launcher-repack-start = 開始
launcher-repack-short = 已轉換的遊戲檔案可以改為較新的格式，但大約需要 { $needed } GB 可用空間。所在磁碟機只有 { $free } GB。
launcher-repack-finished = 遊戲檔案已改為較新的格式。
launcher-repack-stopped = 已完成的部分會保留，可以玩遊戲。用下面的按鈕繼續其餘部分。

## The launcher: why "Low video memory" is on or off

launcher-low-memory-on = 已開啟：此顯示卡有 { $size } GB。
launcher-low-memory-off = 已關閉：此顯示卡有 { $size } GB。
launcher-low-memory-large = 此顯示卡有 { $size } GB。超過 8 GB 時，首次啟動預設關閉。
launcher-low-memory-small = 此顯示卡有 { $size } GB。8 GB 或更少時，首次啟動預設開啟，處理器內建的顯示晶片除外。
launcher-low-memory-open = 如果顯示卡為 8 GB 或更少，下次啟動遊戲時會開啟。此顯示卡有 { $size } GB。
launcher-low-memory-unknown = 無法讀取顯示卡的記憶體大小。
