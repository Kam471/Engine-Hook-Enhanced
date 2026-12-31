### EngineHook: 简体中文 (zh-cn). The source of every text is en.ftl; docs/translating.md says how
### this file is written, checked and tried. Not checked by a native speaker yet.

## Words used in many places

common-on = 开
common-off = 关
common-default = 默认
common-custom = 自定义

## The interface language (this setting)

f10-interface-language = 菜单语言
f10-interface-language-about = 此菜单的语言

## F10: head, pages and the keys at the bottom

f10-tab-graphics = 图形
f10-tab-advanced = 高级
f10-tab-display = 显示
f10-tab-overlay = 叠加层
f10-tab-game = 游戏
f10-tab-achievements = 成就
f10-close = 关闭
f10-warning = 实验性：这些设置可能导致游戏崩溃、画面异常或变慢。请一次只改一项。
f10-experimental = 实验性：仅测试过 { $preset } 配置
f10-experimental-now =
    { $count ->
        [0] 当前：与测试一致
       *[other] 当前：{ $count } 项不同
    }
f10-tried-tested = 已测试
f10-tried-experimental = 实验性
f10-tried-as = 同 { $preset }
f10-note-game = 这些设置优先于存档中记住的设置

f10-key-up-down = 上 下
f10-key-left-right = 左 右
f10-key-enter = Enter
f10-key-del = Del
f10-key-tab = Tab
f10-key-shift-up-down = Shift + 上 下
f10-key-esc = Esc
f10-does-choose = 选择
f10-does-change = 更改
f10-does-default = 默认
f10-does-next-page = 下一页
f10-does-next-group = 下一组
f10-does-close = 关闭
f10-pad-dpad = 方向键
f10-pad-a = A, ×
f10-pad-x = X, □
f10-pad-shoulders = LB RB, L1 R1
f10-pad-triggers = LT RT, L2 R2
f10-pad-b = B, ○
f10-does-choose-change = 选择、更改
f10-does-press = 按下
f10-does-page = 翻页
f10-does-group = 分组
f10-saved-on-closing = 关闭时保存

## F10: what a row shows

f10-mark-now = 立即
f10-mark-pause = 短暂停顿
f10-mark-next-start = 下次启动
f10-mark-not-used = 尚未使用
f10-mark-locked = 已锁定
f10-mark-no-effect = 无效果
f10-mark-not-available = 不可用
f10-mark-part-pause = 部分在短暂停顿后
f10-mark-part-next-start = 部分在下次启动时
f10-reset = 重置
f10-show = 显示
f10-hide = 隐藏
f10-default-is = 默认：{ $value }
f10-now-is = 当前：{ $value }
f10-go-to = 前往 { $setting }
f10-risk-is = 风险：{ $risk }
f10-in-game-code = 游戏代码中：{ $section }
f10-section-video = 视频
f10-section-graphics = 图形
f10-section-advanced-graphics = 高级图形
f10-value-another = 其他值
f10-value-not-read = 尚未读取
f10-value-with-note = { $value }（{ $note }）
f10-note-default = 默认
f10-note-beyond = 超出范围
f10-note-none = 无

f10-applies-now = 立即生效
f10-applies-part-pause = 立即生效，部分在短暂停顿后生效
f10-applies-part-next-start = 立即生效，部分在下次启动游戏时生效
f10-applies-pause = 短暂停顿后生效：游戏会重新设置图形
f10-applies-next-start = 下次启动游戏时生效
f10-applies-not-used = 已保存，但此版本尚未使用

f10-only-with-fsr4 = 仅限 FSR 4 超分辨率
f10-only-with-taa = 仅限有 Temporal AA 且无超分辨率时
f10-only-with-first-person = 仅在开启第一人称视角时
f10-no-shading-rate = 此显卡不支持 variable rate shading
f10-no-fsr4 = 此显卡无法使用 FSR 4
f10-own-refused = 你自己的超分辨率组件未能启动，请查看日志

## F10: buttons that are no setting

f10-give-back = 重置所有图形设置
f10-give-back-about = 所有图形设置恢复默认值，包括高级设置
f10-reset-advanced = 重置高级设置
f10-reset-advanced-about = 本页设置恢复默认值
f10-unsupported = 无效果或存疑
f10-unsupported-about = 游戏不读取的、存疑的，以及由其他行决定的
f10-unsupported-count = 无效果或存疑 ({ $count })
f10-unsupported-short = 无效果
f10-press-again = 再按一次以执行
f10-profile-note = 分辨率和帧数上限保持不变
f10-preset-note = 实验性：两页的主要质量等级

## F10: the line at the bottom when something went wrong

f10-status-file-unused = { $file }：{ $error }（正在使用默认值）
f10-status-line-unused = { $file }：{ $error }（该行未使用）
f10-status-not-saved = 未保存：{ $error }
f10-status-not-applied = 未应用：{ $why }（{ $name }）
f10-status-graphics-refused = 图形设置未应用：{ $name }
f10-status-hdr-changed = 屏幕的 HDR 已改变：游戏下次启动时生效
f10-scaling = 渲染 { $render } -> 输出 { $output }（{ $how }）
f10-scaling-native = 原生
f10-scaling-by = { $name }，{ $percent } %
f10-scaling-by-active = { $name }，{ $percent } %；当前 { $active }
f10-scaling-own = 自备的升采样器

## F10: the headings of the graphics settings

f10-group-audio = 音频
f10-group-distances = 距离与纹理
f10-group-light = 光照与阴影
f10-group-water = 水与反射
f10-group-people = 人物与镜头
f10-group-behaviour = AI 与物理
f10-group-system = 显卡与屏幕
f10-group-screen-effects = 屏幕效果

## F10: the port's own settings

f10-fps-cap = 帧数上限
f10-fps-cap-about = 每秒最多帧数；自动跟随显示器
f10-fps-uncapped = 不限制
f10-present = 呈现
f10-present-about = 无 V-sync：延迟最低；没有 VRR 的显示器上画面会撕裂
f10-present-without-vsync = 无 V-sync (VRR)
f10-present-vsync = V-sync
f10-output = 输出分辨率
f10-output-about = 你看到的画面大小；5120 x 2880 需要超分辨率
f10-upscaler = 超分辨率
f10-upscaler-native = 关（原生）
f10-upscaler-native-about = 不使用超分辨率，最高 3840 x 2160：按输出分辨率渲染
f10-upscaler-rockstar = Rockstar（游戏自带）
f10-upscaler-rockstar-about = 游戏自带的 TAA 超分辨率：场景为 2/3，由 TAA 放大到输出
f10-upscaler-fsr4-about = 用 AMD FSR 4 取代游戏的 TAA，按渲染比例工作
f10-upscaler-own = 你自己的超分辨率组件
f10-upscaler-own-about = 用你安装的超分辨率组件取代游戏的 TAA
f10-upscaler-own-model = 你自己的超分辨率组件会自行选择模型：请保持自动
f10-render-scale = 渲染比例
f10-render-scale-about = FSR 4 渲染的输出分辨率比例；越低越快
f10-scale-native = 100 %（原生）
f10-scale-game = 67 %（游戏自带）
f10-scale-100 = 100 %
f10-scale-77 = 77 %（超高质量）
f10-scale-67 = 67 %（质量）
f10-scale-59 = 59 %（平衡）
f10-scale-50 = 50 %（性能）
f10-fsr4-model = FSR 4 模型
f10-fsr4-model-about = 自动由 AMD 选择适合显卡的模型
f10-auto = 自动
f10-auto-amd = 自动（AMD）
f10-language = 语言
f10-language-about = 游戏文本和菜单的语言
f10-language-auto = 自动（Windows）
f10-subtitles = 字幕
f10-subtitles-about = 以文字显示角色说的话
f10-anti-lag-about = 仅限 AMD：显卡成为瓶颈时降低输入延迟
f10-first-person = 第一人称视角
f10-first-person-about = 开：用按键切换，未另选按键时为 B
f10-first-person-fov = 第一人称视野
f10-first-person-fov-about = 步行时左右能看到多宽；瞄准镜不变
f10-fov-game = 游戏自带
f10-fov-degrees = { $degrees } 度
f10-perf-overlay = 性能叠加层
f10-perf-overlay-about = 简洁：帧率和帧时间。完整：还有负载和内存
f10-perf-compact = 简洁
f10-perf-full = 完整
f10-text-size = 文字大小
f10-text-size-about = 性能叠加层和菜单的大小
f10-size-small = 小
f10-size-medium = 中
f10-size-large = 大
f10-preset = 所有质量等级
f10-preset-about = 实验性：两页的主要质量等级
f10-profile = 主机配置
f10-profile-about = 与该主机相同的图形；分辨率和帧数上限保持不变
f10-low-memory = 显存较少
f10-low-memory-about = 适合 8 GB 显卡：灯光阴影和镜子更粗糙，节省 VRAM
f10-texture-detail = 纹理细节
f10-texture-detail-about = 调低后，纹理会在更近的距离开始变模糊，并节省 VRAM
f10-grass-distance = 草地距离
f10-grass-distance-about = 草地在多远处结束
f10-world-distances = 地面与周围
f10-world-distances-about = 地面与周围换成简单模型的距离

f10-effect-depth-of-field = 景深
f10-effect-depth-of-field-about = 虚化焦外的景物，过场动画中也生效
f10-effect-vignette = 暗角
f10-effect-vignette-about = 四角始终较暗
f10-effect-dark-edges = 屏幕边缘变暗
f10-effect-dark-edges-about = 沿边缘的暗色渐变，独立于暗角
f10-effect-heat-haze = 热浪扭曲
f10-effect-heat-haze-about = 热源上方晃动的空气；雾和光保留
f10-effect-aim-vignette = 瞄准暗角
f10-effect-aim-vignette-about = 瞄准或高速移动时四角变暗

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
f10-value-double = 两倍

## F10: why a row of the game's settings is not an ordinary one

f10-state-unread = 未发现效果：游戏从不读取它

f10-cost-gpu = 越高，GPU 耗时越多
f10-cost-memory = 越高，占用显存越多
f10-cost-both = 越高，GPU 耗时和显存占用越多
f10-cost-processor = 越低，处理器负担越小
f10-cost-on-gpu = 开启会占用 GPU 时间

## F10: the game's graphics settings: the help of those that show only in some scenes or have fewer levels.
## The names of the settings, and the other helps, are still English.

f10-knob-hair-about = 发丝；近处头发多时可见
f10-knob-tessellation-about = 粗糙地面和墙面的起伏；近处可见
f10-knob-decals-about = 弹孔等新痕迹出现的距离
f10-knob-terrain-about = 地面的清晰度；快速移动时可见
f10-knob-trees-about = 风中和反射中的树木；运动时可见
f10-knob-planar-reflections-about = 镜子的质量；画面中有镜子时才可见
f10-knob-hair-simulation-about = 头发的运动；头发动时才可见
f10-knob-alpha-transmission-about = 透过树叶的光；低档在小物体上省略
f10-knob-grass-sun-occlusion-about = 草的阴影；低档没有
f10-knob-texture-upgrades-about = 只影响速度：一帧内变清晰的纹理数
f10-knob-screen-space-sun-about = 阳光下人物的接触阴影，0 到 1
f10-knob-height-map-sun-about = 远处地面的阴影；太阳较低时可见，0 到 1
f10-knob-damage-models-about = 受损物体的模型；只在损坏处可见
f10-knob-decoration-size-about = 人物纹身和血迹的清晰度；近处可见
f10-knob-motion-blur-about = 快速运动的模糊；没有运动就没有
f10-knob-motion-blur-limit-about = 最长的模糊；需要 Motion blur 和运动
f10-knob-motion-blur-strength-about = 模糊的强度；需要 Motion blur 和运动
f10-knob-rt-far-lights-about = 夜间远处路灯的 RT 阴影；需要 RT sun 高于低
f10-knob-rt-moving-things-about = 夜间灯光 RT 阴影中的移动物体；RT 保持开启
f10-knob-sharpening-about = 游戏自带；仅在有 Temporal AA 且无超分辨率时生效
f10-knob-hd-vehicles-about = 近处车辆以完整细节显示
f10-knob-physics-about = 低档和中档的物理更简单；画面不变
f10-knob-reflections-about = 反射贴图：低 128 px，高 256 px

## The achievements' grades, and what stands in the place of a hidden one until it is unlocked

achievement-grade-platinum = 白金
achievement-grade-gold = 金
achievement-grade-silver = 银
achievement-grade-bronze = 铜
achievement-hidden = 隐藏成就
achievement-hidden-about = 解锁后显示

f10-achievements-show = 显示隐藏成就
f10-achievements-show-about = 也显示尚未解锁的隐藏成就的名称和条件
f10-achievements-show-ask = 它们会提前透露部分剧情。再按一次即可显示
f10-achievements-cover = 遮住隐藏成就
f10-achievements-cover-about = 重新遮住尚未解锁的隐藏成就的名称和条件
f10-achievements-count = 已解锁 { $unlocked } / { $all } · { $score } / { $most } G
f10-achievements-not-kept = 目前未保存成就：原因见日志
f10-achievement-unlocked = { $day } 解锁
f10-achievement-found = { $day } 见于存档
f10-achievement-locked = 未解锁

## The game's achievements: the names are the game's own ones, what to do is in our words

achievement-1000 = 罪城有价！
achievement-1000-about = 解锁其他所有成就
achievement-1 = 仿若天堂
achievement-1-about = 完成任务“垂钓”
achievement-2 = 失乐园
achievement-2-about = 完成故事第1章
achievement-3 = 奶*、屁股、毒资
achievement-3-about = 完成故事第2章
achievement-4 = 罪恶城，宝贝！
achievement-4-about = 完成故事第3章
achievement-5 = 世界之巅
achievement-5-about = 完成故事第4章
achievement-6 = 得会见好就收
achievement-6-about = 完成故事的最后一个任务
achievement-7 = 信任
achievement-7-about = 完成任务“早餐行动”
achievement-8 = 洗劫银行
achievement-8-about = 完成故事第3章末尾的银行抢劫任务
achievement-9 = 家事
achievement-9-about = 完成任务“过个家家”
achievement-10 = D调陨落
achievement-10-about = 完成任务“头版头条”
achievement-11 = 劫肌
achievement-11-about = 完成任务“罪恶城国际机场行动”
achievement-12 = 白色风暴
achievement-12-about = 完成任务“野性荣耀行动”
achievement-13 = 漫漫长路
achievement-13-about = 达到100%完成度
achievement-14 = 炫炮特技
achievement-14-about = 完成250次特技
achievement-15 = 样样通，样样松
achievement-15-about = 体验全部9种活动
achievement-16 = 射击专家
achievement-16-about = 在靶场赢得42枚金牌
achievement-17 = 顶趣
achievement-17-about = 在14个地点各赢一场无人机竞速
achievement-18 = 赚钱，不赚吆喝
achievement-18-about = 赢得20场不同的竞速
achievement-19 = 上钩了
achievement-19-about = 在钓鱼比赛中赢过卡尔
achievement-20 = 摇杆大师
achievement-20-about = 打通一款街机游戏
achievement-21 = 重返正途
achievement-21-about = 完成安迪的最后一个任务
achievement-22 = 不是船的问题
achievement-22-about = 完成肯顿的最后一个任务
achievement-23 = 独行骑手
achievement-23-about = 完成比利的最后一个任务
achievement-24 = 陌生人和怪胎
achievement-24-about = 完成8条陌生人任务线
achievement-25 = 供需关系
achievement-25-about = 完成兰迪的最后一个任务
achievement-26 = 甩一甩！
achievement-26-about = 完成泰龙的最后一个任务
achievement-27 = 积极心态
achievement-27-about = 在所有冥想点冥想
achievement-28 = 公平竞争
achievement-28-about = 为布雷特猎取一只独特的动物
achievement-29 = 别碰我的卡组
achievement-29-about = 集齐3套收藏卡
achievement-30 = 窥爽了吧！
achievement-30-about = 在100个地点使用WAiNK
achievement-31 = 最后一事
achievement-31-about = 完成50项挑战
achievement-32 = 亡命同行
achievement-32-about = 与搭档一起摆脱4星通缉
achievement-33 = 购物疗法
achievement-33-about = 被通缉时与搭档连抢3家商店
achievement-34 = 好货不少
achievement-34-about = 用WAiNK扫描100辆载具
achievement-35 = 神枪手
achievement-35-about = 在一次战斗专注中击倒5名敌人
achievement-36 = 猫鼠游戏
achievement-36-about = 驾驶从机场偷来的客机起飞
achievement-37 = 充满挑战的坦克
achievement-37-about = 用偷来的坦克击倒敌人
achievement-38 = 神出鬼没
achievement-38-about = 不被发现地抢劫一家珠宝店
achievement-39 = 极限取款
achievement-39-about = 抢劫5个银行金库并逃脱
achievement-40 = 经典的闪电突击
achievement-40-about = 抢劫一辆运钞车并逃脱
achievement-41 = 快活之州
achievement-41-about = 探索整个雷奥奈达
achievement-42 = 有害生物防治
achievement-42-about = 抢劫9个帮派各一处据点
achievement-43 = 序幕拉开……
achievement-43-about = 在大洋海滩喝一杯鸡尾酒
achievement-44 = 罪过罪过
achievement-44-about = 驾驶蓝色Banshee冲出车行橱窗
achievement-45 = 去打保龄吧
achievement-45-about = 抢劫Kingpin Bowling并逃脱
achievement-46 = 个人最佳
achievement-46-about = 把杰森和露西娅的力量都练到最高
achievement-47 = 行动胜于雄辩
achievement-47-about = 做500件影响犯罪档案的事
achievement-48 = 大概运气不好吧
achievement-48-about = 只用露西娅重做序章的抢劫并徒步逃脱
achievement-49 = 真相就在那里
achievement-49-about = 看看夜里乡间会出现什么
achievement-50 = 全中
achievement-50-about = 60秒内骑着摩托车踢中10名行人
achievement-51 = 抽个小成
achievement-51-about = 洗钱$250,000
achievement-52 = 犒劳自己
achievement-52-about = 在商店花费$100,000
achievement-53 = 小盒子
achievement-53-about = 拥有全部8个车库
achievement-54 = 随时待命
achievement-54-about = 在Scooter Bros.登记10辆载具

## The launcher: the converted game files packed again

launcher-repack-title = 改进游戏文件
launcher-repack-intro = 将已转换的游戏文件改为较新的格式，可能减少游戏卡顿。
launcher-repack-work = 正在转换为较新的格式
launcher-repack-checking = 正在检查文件：上次运行中断了
launcher-repack-reclaiming = 正在释放磁盘空间
launcher-repack-getting-ready = 正在准备
launcher-repack-done = { $done } / { $total } GB
launcher-repack-time-left = 大约还剩 { $minutes } 分钟
launcher-repack-time-soon = 正在计算剩余时间
launcher-why-button = 为什么要这么久？
launcher-why-title = 为什么需要这么久
launcher-repack-why-work = 已转换的纹理和世界数据会重新压缩成处理器在游戏中能更快打开的格式。所有数据都要逐块解压、重新压缩并检查，最多约 257 GB。
launcher-repack-why-once = 只需进行一次。可以停止、玩游戏，之后再继续。其他程序会拖慢速度；在上方分配更多处理器会更快。
launcher-repack-keeps = 可以随时停止。已完成的部分会保留，未全部完成也可以玩游戏。
launcher-repack-offer = 已转换的游戏文件可以改为较新的格式，可能减少游戏卡顿。大约需要 { $minutes } 分钟。
launcher-repack-button = 改进文件
launcher-repack-confirm = 大约需要 { $needed } GB 可用空间，文件会增大约 { $grows } GB。可以随时停止，未完成也可以玩游戏。
launcher-repack-start = 开始
launcher-repack-short = 已转换的游戏文件可以改为较新的格式，但大约需要 { $needed } GB 可用空间。所在驱动器只有 { $free } GB。
launcher-repack-finished = 游戏文件已改为较新的格式。
launcher-repack-stopped = 已完成的部分会保留，可以玩游戏。用下面的按钮继续其余部分。

## The launcher: why "Low video memory" is on or off

launcher-low-memory-on = 已开启：此显卡有 { $size } GB。
launcher-low-memory-off = 已关闭：此显卡有 { $size } GB。
launcher-low-memory-large = 此显卡有 { $size } GB。超过 8 GB 时，首次启动默认关闭。
launcher-low-memory-small = 此显卡有 { $size } GB。8 GB 或更少时，首次启动默认开启，处理器内置的显卡除外。
launcher-low-memory-open = 如果显卡为 8 GB 或更少，下次启动游戏时会开启。此显卡有 { $size } GB。
launcher-low-memory-unknown = 无法读取显卡的显存大小。
