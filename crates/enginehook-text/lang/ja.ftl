### EngineHook: 日本語 (ja). The source of every text is en.ftl; docs/translating.md says how
### this file is written, checked and tried. Not checked by a native speaker yet.

## Words used in many places

common-on = オン
common-off = オフ
common-default = デフォルト
common-custom = カスタム

## The interface language (this setting)

f10-interface-language = メニューの言語
f10-interface-language-about = このメニューの言語

## F10: head, pages and the keys at the bottom

f10-tab-graphics = グラフィック
f10-tab-advanced = 詳細
f10-tab-display = ディスプレイ
f10-tab-overlay = オーバーレイ
f10-tab-game = ゲーム
f10-tab-achievements = 実績
f10-close = 閉じる
f10-warning = 実験的: これらの設定はゲームのクラッシュ、画面の乱れ、速度低下を招くことがあります。一度に一つずつ変更してください。
f10-experimental = 実験的: テスト済みは { $preset } のプロファイルだけです
f10-experimental-now =
    { $count ->
        [0] 現在: テスト済みの設定
       *[other] 現在: { $count } 項目が異なる
    }
f10-tried-tested = テスト済み
f10-tried-experimental = 実験的
f10-tried-as = { $preset } と同じ
f10-note-game = これらの設定はセーブデータの記憶より優先されます

f10-key-up-down = 上 下
f10-key-left-right = 左 右
f10-key-enter = Enter
f10-key-del = Del
f10-key-tab = Tab
f10-key-shift-up-down = Shift + 上 下
f10-key-esc = Esc
f10-does-choose = 選択
f10-does-change = 変更
f10-does-default = デフォルト
f10-does-next-page = 次のページ
f10-does-next-group = 次のグループ
f10-does-close = 閉じる
f10-pad-dpad = 方向キー
f10-pad-a = A, ×
f10-pad-x = X, □
f10-pad-shoulders = LB RB, L1 R1
f10-pad-triggers = LT RT, L2 R2
f10-pad-b = B, ○
f10-does-choose-change = 選択、変更
f10-does-press = 決定
f10-does-page = ページ
f10-does-group = グループ
f10-saved-on-closing = 閉じるときに保存

## F10: what a row shows

f10-mark-now = すぐに
f10-mark-pause = 短い一時停止
f10-mark-next-start = 次回起動時
f10-mark-not-used = 未使用
f10-mark-locked = ロック中
f10-mark-no-effect = 効果なし
f10-mark-not-available = 利用不可
f10-mark-part-pause = 一部は短い一時停止の後
f10-mark-part-next-start = 一部は次回起動時
f10-reset = リセット
f10-show = 表示
f10-hide = 隠す
f10-default-is = デフォルト: { $value }
f10-now-is = 現在: { $value }
f10-go-to = { $setting } へ移動
f10-risk-is = リスク: { $risk }
f10-in-game-code = ゲームのコード内: { $section }
f10-section-video = ビデオ
f10-section-graphics = グラフィック
f10-section-advanced-graphics = 詳細グラフィック
f10-value-another = 別の値
f10-value-not-read = 未読み取り
f10-value-with-note = { $value }（{ $note }）
f10-note-default = デフォルト
f10-note-beyond = 範囲外
f10-note-none = なし

f10-applies-now = すぐに適用
f10-applies-part-pause = すぐに適用、一部は短い一時停止の後
f10-applies-part-next-start = すぐに適用、一部はゲームの次回起動時
f10-applies-pause = 短い一時停止の後に適用: ゲームがグラフィックを再設定します
f10-applies-next-start = ゲームの次回起動時に適用
f10-applies-not-used = 保存済みですが、このバージョンではまだ使われません

f10-only-with-fsr4 = FSR 4 アップスケーラー使用時のみ
f10-only-with-taa = Temporal AA あり、アップスケーラーなしの時のみ
f10-only-with-first-person = 一人称視点がオンのときのみ
f10-no-shading-rate = このグラフィックカードは variable rate shading に対応していません
f10-no-fsr4 = このカードでは FSR 4 を利用できません
f10-own-refused = 独自のアップスケーラーが起動しませんでした。ログを確認してください

## F10: buttons that are no setting

f10-give-back = すべてのグラフィック設定をリセット
f10-give-back-about = 詳細設定も含め、すべてのグラフィック設定をデフォルトに戻します
f10-reset-advanced = 詳細設定をリセット
f10-reset-advanced-about = このページの設定をデフォルトに戻します
f10-unsupported = 効果なし・不明
f10-unsupported-about = ゲームが読まない項目、不明な項目、別の行で決まる項目
f10-unsupported-count = 効果なし・不明 ({ $count })
f10-unsupported-short = 効果なし
f10-press-again = もう一度押すと実行
f10-profile-note = 解像度とフレーム上限はそのままです
f10-preset-note = 実験的：両ページの主な品質レベル

## F10: the line at the bottom when something went wrong

f10-status-file-unused = { $file }: { $error }（デフォルトを使用中）
f10-status-line-unused = { $file }: { $error }（行は未使用）
f10-status-not-saved = 保存されていません: { $error }
f10-status-not-applied = 適用されていません: { $why }（{ $name }）
f10-status-graphics-refused = グラフィック設定が適用されていません: { $name }
f10-status-hdr-changed = 画面の HDR が変わりました。次回の起動からゲームに反映されます
f10-scaling = 描画 { $render } -> 出力 { $output }（{ $how }）
f10-scaling-native = ネイティブ
f10-scaling-by = { $name }、{ $percent } %
f10-scaling-by-active = { $name }、{ $percent } %、使用中 { $active }
f10-scaling-own = 独自のアップスケーラー

## F10: the headings of the graphics settings

f10-group-audio = オーディオ
f10-group-distances = 距離とテクスチャ
f10-group-light = 光と影
f10-group-water = 水と反射
f10-group-people = 人物とカメラ
f10-group-behaviour = AIと物理
f10-group-system = GPUと画面
f10-group-screen-effects = 画面効果

## F10: the port's own settings

f10-fps-cap = フレーム上限
f10-fps-cap-about = 1 秒あたりの最大フレーム数。自動はモニターに合わせます
f10-fps-uncapped = 上限なし
f10-present = プレゼント
f10-present-about = V-sync なしは遅延が最小。VRR 非対応モニターではティアリングが出ます
f10-present-without-vsync = V-sync なし (VRR)
f10-present-vsync = V-sync
f10-output = 出力解像度
f10-output-about = 表示される画像のサイズ。5120 x 2880 はアップスケーラーが必要です
f10-upscaler = アップスケーラー
f10-upscaler-native = オフ（ネイティブ）
f10-upscaler-native-about = アップスケーリングなし、3840 x 2160 まで: 出力解像度で描画します
f10-upscaler-rockstar = Rockstar（ゲーム標準）
f10-upscaler-rockstar-about = ゲーム標準の TAA アップスケーラー: シーンは 2/3、TAA で出力サイズへ
f10-upscaler-fsr4-about = ゲームの TAA の代わりに AMD FSR 4 を描画スケールで使用
f10-upscaler-own = 独自のアップスケーラー
f10-upscaler-own-about = インストールしたアップスケーラーをゲームの TAA の代わりに使用
f10-upscaler-own-model = 独自のアップスケーラーがモデルを選びます: 自動のままにしてください
f10-render-scale = 描画スケール
f10-render-scale-about = FSR 4 が描画する出力解像度の割合。低いほど高速です
f10-scale-native = 100 %（ネイティブ）
f10-scale-game = 67 %（ゲーム標準）
f10-scale-100 = 100 %
f10-scale-77 = 77 %（ウルトラクオリティ）
f10-scale-67 = 67 %（クオリティ）
f10-scale-59 = 59 %（バランス）
f10-scale-50 = 50 %（パフォーマンス）
f10-fsr4-model = FSR 4 モデル
f10-fsr4-model-about = 自動ではグラフィックカードに合うモデルを AMD が選びます
f10-auto = 自動
f10-auto-amd = 自動（AMD）
f10-language = 言語
f10-language-about = ゲームのテキストとメニューの言語
f10-language-auto = 自動（Windows）
f10-subtitles = 字幕
f10-subtitles-about = キャラクターのセリフをテキストで表示
f10-anti-lag-about = AMD のみ: グラフィックカードが限界のときの入力遅延を減らします
f10-first-person = 一人称視点
f10-first-person-about = オン: キーで切り替え。別のキーを選んでいなければ B
f10-first-person-fov = 一人称視点の視野角
f10-first-person-fov-about = 徒歩時に左右がどこまで見えるか。スコープは変わりません
f10-fov-game = ゲーム標準
f10-fov-degrees = { $degrees } 度
f10-perf-overlay = パフォーマンスオーバーレイ
f10-perf-overlay-about = コンパクト: フレームレートと時間。フル: 負荷とメモリも表示
f10-perf-compact = コンパクト
f10-perf-full = フル
f10-text-size = 文字サイズ
f10-text-size-about = パフォーマンスオーバーレイとメニューのサイズ
f10-size-small = 小
f10-size-medium = 中
f10-size-large = 大
f10-preset = すべての品質レベル
f10-preset-about = 実験的：両ページの主な品質レベル
f10-profile = コンソールプロファイル
f10-profile-about = そのコンソールと同じグラフィック。解像度とフレーム上限はそのまま
f10-low-memory = ビデオメモリが少ない場合
f10-low-memory-about = 8 GB のカード向け: 街灯の影と鏡が粗くなり、VRAM を節約します
f10-texture-detail = テクスチャの細かさ
f10-texture-detail-about = 下げると遠くのテクスチャが早めにぼやけ、VRAM を節約します
f10-grass-distance = 草の表示距離
f10-grass-distance-about = 草が途切れる距離
f10-world-distances = 地面と周囲
f10-world-distances-about = 地面と周囲が簡易モデルに変わる距離

f10-effect-depth-of-field = 被写界深度
f10-effect-depth-of-field-about = ピントの外れた部分のぼかし。カットシーンにも適用
f10-effect-vignette = ビネット
f10-effect-vignette-about = 常に四隅を暗くします
f10-effect-dark-edges = 画面端の暗がり
f10-effect-dark-edges-about = ビネットとは別の、画面端に沿った暗いグラデーション
f10-effect-heat-haze = 陽炎
f10-effect-heat-haze-about = 熱でゆらめく空気。霧と光はそのまま
f10-effect-aim-vignette = エイム時のビネット
f10-effect-aim-vignette-about = エイム中や高速移動中に四隅を暗くします

## F10: values of the game's graphics settings

f10-level-low = 低
f10-level-medium = 中
f10-level-high = 高
f10-level-ultra = ウルトラ
f10-value-reduced = 軽減
f10-value-full = フル
f10-value-half = 1/2
f10-value-between = 中間
f10-value-quarter = 1/4
f10-value-eighth = 1/8
f10-value-normal = 標準
f10-value-double = 2 倍

## F10: why a row of the game's settings is not an ordinary one

f10-state-unread = 効果は見つかりません: ゲームはこれを読みません

f10-cost-gpu = 高いほどGPU時間が増えます
f10-cost-memory = 高いほどビデオメモリを使います
f10-cost-both = 高いほどGPU時間とビデオメモリを使います
f10-cost-processor = 低いほどCPUの負担が減ります
f10-cost-on-gpu = オンにするとGPU時間を使います

## F10: the game's graphics settings: the help of those that show only in some scenes or have fewer levels.
## The names of the settings, and the other helps, are still English.

f10-knob-hair-about = 髪の束。近くに髪が多いときに見えます
f10-knob-tessellation-about = 荒れた地面や壁の起伏。近くで見えます
f10-knob-decals-about = 弾痕などの新しい跡が現れる距離
f10-knob-terrain-about = 地面の鮮明さ。速く移動すると見えます
f10-knob-trees-about = 風に揺れる木と反射の木。動きの中で見えます
f10-knob-planar-reflections-about = 鏡の品質。鏡が映っているときだけ見えます
f10-knob-hair-simulation-about = 髪の動き。髪が動くときだけ見えます
f10-knob-alpha-transmission-about = 葉を通る光。「低」は小さい物で省きます
f10-knob-grass-sun-occlusion-about = 草の影。「低」では出ません
f10-knob-texture-upgrades-about = 速さだけ: 1 フレームで鮮明になるテクスチャの数
f10-knob-screen-space-sun-about = 日なたの人物の接触影、0 から 1
f10-knob-height-map-sun-about = 遠くの地面の影。太陽が低いと見えます。0 から 1
f10-knob-damage-models-about = 壊れた物のモデル。損傷でだけ見えます
f10-knob-decoration-size-about = 人物のタトゥーと血の鮮明さ。近くで見えます
f10-knob-motion-blur-about = 速い動きのぼかし。動きがなければ出ません
f10-knob-motion-blur-limit-about = 最も長いぼかし。Motion blur と動きが必要
f10-knob-motion-blur-strength-about = ぼかしの強さ。Motion blur と動きが必要
f10-knob-rt-far-lights-about = 夜の遠い街灯の RT 影。RT sun が「低」より上で有効
f10-knob-rt-moving-things-about = 夜、ランプの RT 影に入る動く物。RT はオンのまま
f10-knob-sharpening-about = ゲーム独自。Temporal AA あり、アップスケーラーなしの時だけ有効
f10-knob-hd-vehicles-about = 近くの車両をフルディテールで表示
f10-knob-physics-about = 「低」と「中」は簡単な物理演算。画面は変わりません
f10-knob-reflections-about = 反射マップ: 低 128 px、高 256 px

## The achievements' grades, and what stands in the place of a hidden one until it is unlocked

achievement-grade-platinum = プラチナ
achievement-grade-gold = ゴールド
achievement-grade-silver = シルバー
achievement-grade-bronze = ブロンズ
achievement-hidden = 隠し実績
achievement-hidden-about = 解除すると表示されます

f10-achievements-show = 隠し実績を表示
f10-achievements-show-about = まだ解除していない隠し実績の名前と条件も表示します
f10-achievements-show-ask = プレイする前にストーリーの一部がわかってしまいます。もう一度押すと表示します
f10-achievements-cover = 隠し実績を隠す
f10-achievements-cover-about = まだ解除していない隠し実績の名前と条件を再び隠します
f10-achievements-count = 解除 { $unlocked } / { $all } · { $score } / { $most } G
f10-achievements-not-kept = 実績は現在保存されていません。理由はログにあります
f10-achievement-unlocked = { $day } に解除
f10-achievement-found = { $day } セーブデータ
f10-achievement-locked = 未解除

## The game's achievements: the names are the game's own ones, what to do is in our words

achievement-1000 = バイスはナイスでプライスレス！
achievement-1000-about = ほかのすべてを解除する
achievement-1 = まさに楽園
achievement-1-about = ミッション「ちょっとした釣り」をクリアする
achievement-2 = 失楽園
achievement-2-about = ストーリーのチャプター1をクリアする
achievement-3 = 酒池肉金
achievement-3-about = ストーリーのチャプター2をクリアする
achievement-4 = バイスシティ ベイビー！
achievement-4-about = ストーリーのチャプター3をクリアする
achievement-5 = 世界最高峰
achievement-5-about = ストーリーのチャプター4をクリアする
achievement-6 = 引き際が肝心
achievement-6-about = ストーリーの最後のミッションをクリアする
achievement-7 = 信じる
achievement-7-about = ミッション「朝飯前」をクリアする
achievement-8 = 銀行破り
achievement-8-about = ミッション「カルテル強盗」をクリアする
achievement-9 = 家族は大切
achievement-9-about = ミッション「子どもの遊び」をクリアする
achievement-10 = DWNFALL
achievement-10-about = ミッション「ヘッドライナー」をクリアする
achievement-11 = ハイジャック発生
achievement-11-about = ミッション「バイスシティ国際空港テイクダウン」をクリアする
achievement-12 = 雪嵐
achievement-12-about = ミッション「サベージグローリー作戦」をクリアする
achievement-13 = 長い道のり
achievement-13-about = 達成率100%にする
achievement-14 = スタントライダーズ
achievement-14-about = スタントを250回決める
achievement-15 = 広く浅く
achievement-15-about = 9種類のアクティビティをすべて試す
achievement-16 = ザ・シューティスト
achievement-16-about = 射撃場で金メダルを42個取る
achievement-17 = トップファン
achievement-17-about = 14か所すべてでドローンレースに勝つ
achievement-18 = 名誉より賞金
achievement-18-about = 20種類のレースで勝つ
achievement-19 = こっちに食いつけ
achievement-19-about = 釣り勝負でカルに勝つ
achievement-20 = 華麗なスティックさばき
achievement-20-about = アーケードゲームを1つクリアする
achievement-21 = 更生への道
achievement-21-about = アンディの最後のミッションをクリアする
achievement-22 = これはボートの事故じゃない
achievement-22-about = ケントンの最後のミッションをクリアする
achievement-23 = 孤独のライダー
achievement-23-about = ビリーの最後のミッションをクリアする
achievement-24 = 不審者と変質者
achievement-24-about = 見知らぬ人のミッションシリーズを8つ終える
achievement-25 = 需要と供給
achievement-25-about = ランディの最後のミッションをクリアする
achievement-26 = スピンオンディス！
achievement-26-about = タイロンの最後のミッションをクリアする
achievement-27 = ポジティブに物事を捉える
achievement-27-about = すべての瞑想スポットで瞑想する
achievement-28 = フェアゲーム
achievement-28-about = ブレットのために珍しい動物を狩る
achievement-29 = 人のデッキに触るな
achievement-29-about = コレクションカードを3セットそろえる
achievement-30 = このWAiNK野郎！
achievement-30-about = 100か所でWAiNKを使う
achievement-31 = 最後の仕上げ
achievement-31-about = チャレンジを50個達成する
achievement-32 = お熱な二人
achievement-32-about = パートナーと一緒に手配度4から逃げ切る
achievement-33 = ショッピングセラピー
achievement-33-about = 手配中のままパートナーと3軒続けて店を襲う
achievement-34 = 乗り回せ
achievement-34-about = WAiNKで乗り物を100台スキャンする
achievement-35 = ガンスリンガー
achievement-35-about = 1回の戦闘フォーカスで敵を5人倒す
achievement-36 = キャッチ・ミー・イフ・ユー・キャン
achievement-36-about = 空港で奪った旅客機で離陸する
achievement-37 = 戦車に挑戦
achievement-37-about = 奪った戦車で敵を倒す
achievement-38 = コソ泥
achievement-38-about = 気づかれずに宝石店を襲う
achievement-39 = 最大額のお引き出し
achievement-39-about = 銀行の金庫室を5か所襲って逃げる
achievement-40 = 古典的ブリッツ・プレイ
achievement-40-about = 現金輸送車を襲って逃げる
achievement-41 = グッドタイムステート
achievement-41-about = レオナイダをすべて探索する
achievement-42 = 害虫駆除
achievement-42-about = 9つのギャングのアジトを1か所ずつ襲う
achievement-43 = イン・ザ・ビギニング…
achievement-43-about = オーシャンビーチでカクテルを飲む
achievement-44 = キャピタルオフェンス
achievement-44-about = 青いBansheeで販売店のショーウィンドウを突き破る
achievement-45 = ボウリングに行こうぜ
achievement-45-about = Kingpin Bowlingを襲って逃げる
achievement-46 = 自己ベスト
achievement-46-about = ジェイソンとルシアの筋力を最大にする
achievement-47 = 行動は雄弁
achievement-47-about = 犯罪プロファイルが変わる行動を500回する
achievement-48 = ツイてなかった
achievement-48-about = ルシア1人でプロローグの強盗を再現し、走って逃げる
achievement-49 = 真実はそこにある
achievement-49-about = 夜の田舎に何が現れるか確かめる
achievement-50 = ピン10本
achievement-50-about = 60秒以内にバイクから歩行者を10人蹴る
achievement-51 = 割のいい仕事
achievement-51-about = $250,000を資金洗浄する
achievement-52 = 自分へのご褒美
achievement-52-about = 店で$100,000使う
achievement-53 = リトル・ボックス
achievement-53-about = 8つのガレージをすべて手に入れる
achievement-54 = スタンバイ中
achievement-54-about = Scooter Bros.に乗り物を10台登録する

## The launcher: the converted game files packed again

launcher-repack-title = ゲームファイルの改善
launcher-repack-intro = 変換済みのゲームファイルを新しい形式にします。ゲームのカクつきが減ることがあります。
launcher-repack-work = 新しい形式に変換中
launcher-repack-checking = ファイルを確認中：前回は途中で切れました
launcher-repack-reclaiming = ディスクの空きを増やしています
launcher-repack-getting-ready = 準備中
launcher-repack-done = { $done } / { $total } GB
launcher-repack-time-left = 残り約{ $minutes }分
launcher-repack-time-soon = 残り時間を計算中
launcher-why-button = なぜ時間がかかりますか？
launcher-why-title = 時間がかかる理由
launcher-repack-why-work = 変換済みのテクスチャとワールドのデータを、プレイ中にプロセッサーがより速く開ける形式に圧縮し直しています。すべてを一つずつ展開し、圧縮し直して確認します。最大で約257 GBです。
launcher-repack-why-once = 行うのは一度だけです。止めて遊び、後で続けられます。ほかのプログラムがあると遅くなります。上でプロセッサーの使用を増やすと速くなります。
launcher-repack-keeps = いつでも止められます。終わった分は残り、途中でもゲームを遊べます。
launcher-repack-offer = 変換済みのゲームファイルを新しい形式にできます。ゲームのカクつきが減ることがあります。約{ $minutes }分かかります。
launcher-repack-button = ファイルを改善
launcher-repack-confirm = 約{ $needed } GBの空きが必要で、ファイルは約{ $grows } GB大きくなります。いつでも止められ、途中でもゲームを遊べます。
launcher-repack-start = 開始
launcher-repack-short = 変換済みのゲームファイルを新しい形式にできますが、約{ $needed } GBの空きが必要です。保存先のドライブの空きは{ $free } GBです。
launcher-repack-finished = ゲームファイルは新しい形式になりました。
launcher-repack-stopped = 終わった分は残り、ゲームを遊べます。残りは下のボタンで続けられます。

## The launcher: why "Low video memory" is on or off

launcher-low-memory-on = オン: このカードは { $size } GB です。
launcher-low-memory-off = オフ: このカードは { $size } GB です。
launcher-low-memory-large = このカードは { $size } GB です。8 GB を超える場合、初回起動時はオフです。
launcher-low-memory-small = このカードは { $size } GB です。8 GB 以下の場合、初回起動時はオンです。プロセッサ内蔵グラフィックスは除きます。
launcher-low-memory-open = カードが 8 GB 以下なら、次回のゲーム起動時にオンになります。このカードは { $size } GB です。
launcher-low-memory-unknown = グラフィックスカードのメモリを読み取れませんでした。
