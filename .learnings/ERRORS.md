# 构建经验

- Forge 1.20.1 的 `renderComponentTooltipFromElements` 会把调用者提供的列表直接交给可编辑的 `RenderTooltipEvent.GatherComponents`。Neo ECO AE 20.5.9 用 `List.of` 传入自定义组件，JEI 提示监听器追加时会崩溃。应在 Forge 渲染入口复制为可写列表，并用不可变输入验证原有组件与追加提示都能渲染。见 [SH-Better-UI #133](https://github.com/dishanhai/SH-Better-UI/issues/133)。

- PCL 开启版本隔离时，语音取物在当前实例的 `config/sh_common_lib/voice/` 中查找 Whisper 和多语言模型。看到缺少组件提示时，先按运行中的客户端目录核对文件。Windows 的 ZIP 将程序和依赖 DLL 放在 `Release/`，安装后须位于同一目录。F4 每次开始时检查依赖，补齐后即可重试。

- 替换已注册的玩偶外观时，核对玩家实际指向的方块 ID。此次山海的立体实验版有 24 个部件，旧版有 41 个。用方块状态和物品引用追到最终模型，再对照实例所加载的 JAR 核验几何、UV 及透明皮肤；仅导出 Blockbench 工程或更新另一位贡献者的模型不会替换山海摆件。

- 山海 Fumo 的坐姿腿朝前伸，皮肤的脚底面应朝向腿的前端，袜筒和鞋边沿腿长连续取样。把白袜叠在黑鞋底板上会从斜上方看到台阶。山海的齐刘海用脸部正面 UV 表现发束，从斜上方核对眉眼上方的齐边。额前叠放方块会露出亮顶边，中央看起来像贴片。核对脚掌贴地、旋转后的四向轮廓，以及舞动时模型中心没有左右位移或倾斜。

- 用 Blockbench 导出的 OBJ 校准坐姿腿时，按每个面的四个顶点比对 UV，并将 OBJ 的 V 换算到游戏贴图的上边缘原点。仅比对取样矩形会漏掉鞋底的左右镜像。

- Forge 的 SHBUI 后备玩偶掉落表通过可选物品标签引用单装物品。新增变体时需要同时添加标签，否则单装的玩偶能放置却不会掉落。完成后用隔离存档复验单装和双装迁移。

- Fumo 加立体细节时，用游戏实际纹理做正背面预览，并确保相互重叠的露出面有深度差。后发分片若与上层使用同一平面，移动视角会出现闪纹。

- Fumo 音量应同时核对 Ogg 解码后的电平与游戏播放增益。提高源文件的电平可以维持现有衰减和播放范围。此次原音轨平均约 −23 dBFS；本机 libsndfile 在写 Vorbis 时中途退出，改用 FFmpeg 编码后复测为 +8.04 dB，峰值 −2.80 dBFS。

- SHCLIB 编译和运行测试时会直接读取 SHBUI 的本地 JAR。两个仓库同时重写和读取同一个 JAR 会间歇出现 ZIP 页尾缺失和找不到类。先完成 SHBUI 构建，再跑 SHCLIB。

- 校准 Fumo 摆件的坐姿尺寸时，以实际模组 JAR 的方块模型几何为准。ExtendedAE 1.4.19 的鱼大选择框高一格，模型最高点却是 20.5 个单位。调整外观时同时核对落地坐标、物品预览和四个朝向的判定范围。

- 跨版本新增合成配方时，照对应模块的原版格式填写原料键。Forge 1.20.1 和 NeoForge 1.21.1 使用带 `item` 的对象，NeoForge 26.1.2 使用直接的物品 ID 字符串。

- SHCLIB 0.4.1 的 Forge SHBUI 1.0.11 开发包已不在默认路径，NeoForge 26.1.2 的 1.0.11-alpha.8 包缺少当前源码引用的控件及世界覆盖接口。构建现按平台选取最新的兼容本地包，Forge 和 NeoForge 26.1.2 的最低版本分别为 1.0.12 和 1.0.12-alpha.8。遇到大量 `sh_better_ui` 类找不到时，先核对 Gradle 选中的 JAR 是否存在，再检查其中的实际类和平台版本。

- 对三个 Minecraft 版本共用的取物逻辑，用 `ItemStack#getItem().isEnabled(level.enabledFeatures())` 判断物品是否启用。NeoForge 1.21.1 和 26.1.2 的 `ItemStack` 上没有承载该判断的方法。选择快捷键时也需核对 SHBUI 的默认绑定，F8 已用于其控制面板。

- 主控中心的 JEI 扩展详情将搜索设置和素材渲染优化分区。两项各有独立开关，验证时应覆盖单独关闭搜索增强后素材渲染优化仍生效的场景。

- 同一工作区并行修改信标时，若 `BeaconWorldMarkers` 与各端世界渲染器暂时出现方法签名不匹配或缺少 `BeaconBeamPreference`，先核对相关文件是否已齐全，再重跑受影响加载器的构建。此次在信标改动齐全后重跑 Forge 1.20.1 通过。

- JEI 的素材渲染优化需求须保留原有同屏素材数量和布局。按实际 JEI 版本核对模型提交或图集刷新路径，使用同一素材页对比帧时间。
- NeoForge 26.1.2 会继承 1.21.1 源码。仅用于旧版 `BakedModel` 渲染的实现需要排除，或在 26.1.2 下提供同路径替换，否则新版编译会尝试解析已移除的类型。

- SHBUI NeoForge 26.1.2 有本端的 `UIApis`，不会继承旧端服务别名。启用 UUK 电脑遥测时应同时声明 `COMPUTER_STATUS` 服务键和 `COMPUTER_STATUS_READ` 能力键，内核注册参数分别使用两者。

- 用 Gradle 临时加入跨版本游戏内回归时，设置 `sourceSets.main.java.destinationDirectory` 可让 ModDev 与 ForgeGradle 同时使用隔离类目录。只改 `compileJava.destinationDirectory` 可能仍让启动器加载项目默认输出。Forge 开发环境加载发布版 AE2 15.4.10 时，还需提供 GuideME 20.1.x 并启用 Mixin 的 SRG 到开发名称映射。

- 世界标签投影为有偏移的 HUD 玻璃框后，按锚点夹角判定会漏掉框内区域。用同一套屏幕边界计算绘制与命中，距离缩放后再加 GUI 像素容差。传送使用当前展开目标，并复核目录和物品状态。
- 将默认开启的百工投影改为主动开启时，旧物品的模式位 30 表示关闭。直接翻转默认值会让曾关闭投影的旧物品反而打开。读取时清除旧位，使用独立的启用标记记录新选择，同时保留其他模式位。
- JEI 附着于普通背包和工作台时，玩家菜单没有 AE2 的客户端储存仓库。可下单角标要由服务端根据玩家可访问的在线 ME 网络提供合成目标，并随连接、维度及设置变更清除客户端快照。仅验证 ME 终端和样板预览无法覆盖这些页面。

- ExtendedAE 2.2.43 的已编码加工样板详情由 `ContainerPattern` 承载。它从当前样板解码主产物且没有 ME 储存终端的 `Repo`。JEI 样板预览中的角标需要直接读取预览上下文，并在退出后清除；ME 网络的可合成状态仍由终端同步。

- 世界信标的名称与距离应在世界渲染阶段按信标坐标提交。固定在右上角并注册为最高层的 GUI 卡片会盖住小地图的坐标和群系文字。NeoForge 26.1.2 通过世界状态提取和几何提交事件绘制，Forge 1.20.1 与 NeoForge 1.21.1 使用世界渲染阶段事件。
- 百工物品配置通过快捷键重开时会构造新 Screen。将分组 ID 和页码写入现有客户端偏好，并在新窗口按实际布局夹取页码，可以兼容分组重排和 GUI 缩放。

- JEI NeoForge 19.70.0.469 的发布 JAR 会在 `IngredientListRenderer.renderBatch` 中复用 `this` 和 `GuiGraphics` 的槽位。Mixin 在方法尾部读取这些槽位会触发 `VerifyError`，JEI 捕获后跳过整个 GUI 的创建。应从外层调用的操作数取得绘图参数，并用实际发布 JAR 验证转换后的类。

- 百工·寰宇的 AE2 实测需要把无线接入点背面接到在线网络。接入点默认朝向可能使测试仅有电源与驱动器在线。用 Gradle 初始化脚本临时加入服务端断言时，把测试编译输出放在隔离目录，避免其他构建清理同一个类输出。

- SHBUI 的同版本早期 JAR 可能缺少源码已声明的 `GraphicIcon.AE2_ORDERABLE`。应先构建对应加载器的 SHBUI，再从实际 JAR 核对常量与纹理。旧 JAR 缺少该常量时，SHCLIB 跳过可下单角标绘制。
- Forge 1.20.1 的 SHBUI 旧包 `sh_better_ui-1.0.11.jar` 与带平台后缀的新包同为 `sh_better_ui` 1.0.11。两份并存时，实例的 `debug.log` 显示 Forge 选中了缺少 `LayeredScreen` 的旧包，导致 SHCLIB 0.4.0 注册百工快捷配置时崩溃。部署时检查实例 `mods` 中实际参与加载的同 mod ID JAR，并确认所选 Forge 包含有该类。

- 0.4.0 跨版本工具事件要以实际依赖为准。NeoForge 26.1.2 将破坏事件迁移到 event.level.block.BreakBlockEvent，熔炼 assemble 只收输入，工具能力收到 ItemInstance。Forge 1.20.1 的 LivingChangeTargetEvent 使用 getNewTarget 和 setNewTarget。连锁任务从各端破坏事件登记，在玩家 tick 执行，可同时避免依赖新版已移除的服务器任务接口和在取消破坏时误触发。

- Git Bash 通过 Unix Gradle wrapper 启动 Windows JVM 时，临时目录可能被解析为 `C:jtmp`。在 Git Bash 中用 `cmd.exe //d //c gradlew.bat` 启动 Windows wrapper，并传入 `TEMP=C:/jtmp TMP=C:/jtmp JAVA_TOOL_OPTIONS=-Djava.io.tmpdir=C:/jtmp` 后，三个 0.4.0 目标均能正常构建。若环境已有反斜杠路径形式的 `GRADLE_OPTS`，本次启动也统一设为 `GRADLE_OPTS=-Djava.io.tmpdir=C:/jtmp`。

- 玩家信息 HUD 使用当前页实际显示过的最大文字宽度。用理论最大坐标和所有群系名称预留空间会让正常内容右侧留白过大。宽度应按页记录，翻页时读取目标页的宽度，窗口空间不足时受可用宽度限制。

- 在 Git Bash 中，WindowsApps 目录随 Codex 提供的 `rg` 可能报 `Exec format error`。可用 `git grep` 查已跟踪文件，用 Git Bash 自带的 `grep` 查未提交的上游源码。跨模组自动发现还需核对实际依赖 JAR；NeoForge 1.21.1 的 SHBUI 1.0.11 早期构建含内置 AE2 自动化，第三方模块入口需使用更新的同版本构建。

- `controlCenterDraftTest` 只加载主源码输出和独立验证类，不含游戏运行库。用该任务直接验证客户端配置读写时，存储类应保持纯 JDK 依赖，以免初始化 SLF4J 时出现 `NoClassDefFoundError`。

- 跨 1.20.1、1.21.1 和 26.1.2 共享的数值设置页应使用共同的 `StringWidget` 构造方法；26.1.2 移除了旧版的 `alignLeft` 和 `alignCenter` 链式方法。

- 主控中心动效的参照是对应加载器上的 SHBUI 原生控制面板。旧两端复用标题胶囊、正文形变与帧交接，26.1.2 的原生页即时切换。实现前核对源码和实际依赖 JAR，避免把额外位移、指示条和发光叠在共用控件上。

- 隔离客户端按标签定位主控中心的返回按钮时，应只选可见控件。设置子组会预建同名的隐藏返回按钮，其坐标可与当前可见的开关重合。缩小窗口后再断言实际逻辑视口，原版可能自动降低 GUI 缩放。

- 共享控制中心的页面与设置组可能正在同时迁移动效接口。向面板加分类时只改分组和保存入口，重跑构建前核对页面与设置组签名，并确认 NeoForge 26.1.2 的独立页面仍能引用所需的共用动效类。

- 百工状态动画中的粒子只绘制在透明像素上。角色轮廓会遮掉部分预设坐标，应对最终输出的透明度逐帧验重，确保每帧保留预期的光效。

- 生成 Minecraft 物品帧序列时，按实际刀刃像素范围计算高光的位置，并逐帧比较像素与透明轮廓。只检查条带尺寸和索引会漏掉高光移出刀刃后产生的重复帧。

- NeoForge 26.1.2 已移除 `ItemAbilities.DEFAULT_PICKAXE_ACTIONS` 等挖掘能力集合。跨版本工具在 26.1.2 使用原版 `TOOL` 组件和方块标签判断挖掘与掉落，`canPerformAction` 继续声明剥皮、铺路和耕地等交互能力。

- HUD 在空间不足时，逐个尝试保留数据行若每次都新建面板，会重复测量之前所有行的文字；每次刷新数据都会再次触发。行高一致且宽度由最长文字决定时，应缓存每行测量并复用尺寸计算，同时核对缩放边界和原有优先级。
- NeoForge 26.1.2 的硬件遥测回退路径与旧版本不同：CPU、内存和磁盘原先在调用线程读取。HUD 开启这些项目时，应在后台限频采样并返回缓存，不能只检查旧版本的异步服务。
- 无线终端的已绑定网络不等于玩家当前可连接的网络。查询 AE2 HUD 数据时应使用终端自己的宿主检查范围和供电，避免只调用 `getLinkedGrid` 就暴露远程网络；扩展终端可能覆盖宿主和量子连接行为。

- Forge 1.20.1 和 NeoForge 1.21.1 构建可能被公告模块 `AnnouncementCatalog` 中缺少 `Locale` 符号阻断。核对该模块的当前工作区改动后再修复，并重跑受影响的构建。

- 为隔离的 Minecraft 1.21.1 客户端手写 `options.txt` 且含现代按键名称时，需写入 `version:3955`。缺少数据版本会让旧版按键转换器把 `key.keyboard.f9` 当整数解析，导致帧率上限和首次引导等其余选项也未加载。

- NeoForge 26.1.2 首轮资源重载期间，`GuiGraphicsExtractor.text` 会提交尚未加载的 `gui_text` 管线，异常发生在稍后的绘制阶段。启动浮层仅提交原版已预加载的填充管线。独立服务端的物品堆叠烟测应在 `ServerStartedEvent` 执行，`FMLCommonSetupEvent` 阶段物品组件仍可能未绑定。
- NeoForge 26.1.2.126 上，KubeJS 8.0.6 的 `WorldLoaderMixin` 无法注入。用 KubeJS 8.0.8、Rhino 2101.2.8-build.91 和 Better Advanced Tooltips 2601.1.0-build.9 运行 GameTest 时，`ShParcels` 已能从脚本创建密封货匣。

- Forge 1.20.1 和 NeoForge 1.21.1 的启动浮层绘完早期窗口后保留了从下往上的 framebuffer 投影。后接 GUI 绘制时，要恢复进入浮层前的投影和模型视图，并在游戏内用高 GUI 缩放复验坐标。
- 原版 `LevelLoadingScreen` 会把尚未收到状态的区块绘成不透明黑色。替换区块图时应保留原版背景与旁白更新，并从原版进度监听器读取进度。
- 初次资源加载时，翻译表可能早于字形提供器生效。实测启动浮层的中英文都会显示方框，启动指示条应独立于 Minecraft 的字体绘制。
- 装入 AE2 等模组后，加载器可能在 Minecraft 进度条下方追加原生进度条。原生显示多个进度时先让出 SHCLIB 指示条的区域，避免盖住加载状态。

- SH-Better-UI 的 NeoForge 26.1.2 内核构建即使有 JAR，也可能缺少 `UiScreen` 等客户端 API。消费模组构建前需要核对 JAR 中的 `META-INF/neoforge.mods.toml` 与所用 API。

- 双加载器共用的加载卡片用 `Font.substrByWidth(Component, width)` 裁剪带样式文本时，返回值是 `FormattedText`。先用 `Language.getVisualOrder` 生成 `FormattedCharSequence`，再传给 `GuiGraphics.drawString`，以保留样式和文字方向。
- Quick Play 可能在启动浮层的完成回调内同步开始读档。启动分析在实际进世界前结束，避免把读档同时记入启动报告和世界报告。

- 小窗口 HUD 的分数缩放会破坏 Minecraft 位图字形的细笔画。自动排版优先按物理像素对齐，并以原版字高作为省略数据行的默认阈值。小窗口或分数像素缩放时关闭字形柔边，继续独立绘制玻璃背景。验收用 F2 原始帧比较，避免窗口截图的二次缩放掩盖差异。
- 验证 FCS 动态色板时，对照色板长度和文字对应的取样步长，选择不同周期相位。十字符的「SHCLIB HUD」使用十色山海朝霞色板时每 500 毫秒循环，取样 0 和 1000 毫秒会得到相同的颜色。

- NeoForge 离线构建若缺少 Modrinth 的 Mekanism 和 Applied Mekanistics 缓存，可分别通过 `-PmekanismJar` 和 `-PappliedMekanisticsJar` 指向对应版本的本地 JAR 后重跑。

- SHBUI 主控面板默认占用 F8，SHCLIB 的 HUD 位置编辑器在两者共存时应使用其他默认键。已有绑定仍由原版按键配置管理，SHCLIB 主控中心提供 HUD 布局编辑入口。
- 隔离 NeoForge 开发客户端时设置 ModDev 的 `run.gameDirectory`，保留其生成的 `--gameDir .`。额外传入 `--gameDir` 会让 ModLauncher 拒绝启动。
- 用整合包 JAR 跑隔离 NeoForge GameTest 时，直接把本地 JAR 加入 `runtimeOnly` 可能不会进入 ModLauncher 的模组清单。将 JAR 放入测试用 `gameDirectory/mods`，启动后核对模组清单。
- NeoForge 1.21.1 单独运行时也出现过 `glfwWaitEventsTimeout` 原生崩溃，Java 堆栈位于 `RenderSystem.limitDisplayFPS`。可用隔离测试目录的无上限帧率配置绕过该调用，并保留崩溃日志。
- NeoForge 离线构建缺少 Mekanism 或 Applied Mekanistics 时，按当前 `neoforge/build.gradle` 固定的 Modrinth 版本下载两份 JAR 到临时目录，再用 `-PmekanismJar` 和 `-PappliedMekanisticsJar` 指定。两项都是编译依赖，单独验收 HUD 时无需把它们安装进客户端。
- Forge 1.20.1 读取 1.21.1 的世界副本时，随机序列存档会报反序列化错误。双端客户端验收应分别复制对应 Minecraft 版本的测试世界。

- JEI 快捷键的翻译反馈需要着色时，保留 `Component.translatable` 返回的 `MutableComponent` 类型。`withStyle` 属于 `MutableComponent`，将三元表达式结果声明成 `Component` 会导致两端编译失败。

- Maven 发布：`MavenArtifact.builtBy` 需要任务或任务提供器。ForgeGradle 较晚注册 `reobfJar`，用闭包延迟查询任务提供器，确保发布时先重映射 JAR。
- Forge 1.20.1 的创造模式右键会把返回堆叠的数量恢复为使用前的数量。物品消耗自己并同步向背包发货时，发货可能填进手持槽。货匣在服务端的创造模式右键事件中完成拆封，避开这一步数量恢复。
- 在独立 JVM 中用 Rhino 验证货匣时，Forge 的原版物品注册表包装器在启动后锁定。探针通过 Forge 注册表注册临时测试物品，正式游戏仍由加载器的注册事件完成。
- 共用 HUD 编辑器自行绘制背景和控件，避免 1.21.1 的 `Screen.render` 在预览之上再画一次背景。原版容器默认把释放事件交给指针下的控件，跨边缘拖动需要把释放事件交还给开始拖动的控件。
- 两端 Gradle 项目位于公用库根目录的子目录，引用同级模组产物要从各子项目向上两级。两端的原版副手索引均由 `Inventory.SLOT_OFFHAND` 提供。
- SH-Better-UI 使用本地 JAR 依赖时，版本对应的文件缺失可能直到 Java 编译阶段才表现为大量类找不到；应核对两端配置版本及实际产物路径，并同步检查模组元数据中的最低版本。
- 移植 JEI 取无限盘时，需同时验证供给行为和元件工作台的编辑入口。AE2 创造存储元件可从工作台追加过滤项，单材料无限盘应使用独立物品、单目标数据组件和 AE2 存储元件处理器。交付时同步检查悬停提示和可复制的项目相对路径。
- AE2 的库存计数使用材料基础单位。无限盘申报 `Long.MAX_VALUE` 时，同种材料的普通库存或第二张无限盘会使原版 AE2 累加溢出。三端的逐项累加和批量合并都经过 `VariantCounter.add`，可在这里限制正向累加的上界。
- 双端开发客户端并行运行时，Forge 1.20.1 曾在 `RenderSystem.limitDisplayFPS` 中触发 `glfw.dll` 访问冲突。保留 `hs_err_pid*.log`，关闭另一端后单独复测，再判断是否与功能改动有关。
- 使用同级 SH-Better-UI 产物时，Forge `reobfJar` 曾报 `zip END header not found`，NeoForge 开发客户端也曾在运行中找不到产物随后确认含有的 `NativeInput$Key`。先核对 JAR 的 ZIP 校验及所需类，再用 `-PshBetterUiJar` 固定校验过的副本跑构建和客户端，避免同级产物被重写。

- 为部分 Minecraft 版本单独增加语言资源目录时，避免与共用资源的 `assets/<namespace>/lang/<locale>.json` 同路径。Gradle 不会合并两份语言 JSON。公告使用独立资源命名空间，由 Minecraft 汇总翻译键。

- Forge 在 Windows 上执行 `processResources` 时曾报输出目录中的 `assets` 不存在，命令结束后该目录可正常读取。使用 `--no-watch-fs` 重跑构建成功，并从重新生成的 JAR 验证了预设资源。
- NeoForge 26.1.2 子项目没有单独的 Gradle Wrapper。从项目根目录用 `./neoforge/gradlew -p neoforge-26.1.2`，并为该构建指定 JDK 25。
- Minecraft 26.1.2 移除了 `Minecraft.tell` 与 `StringSplitter.componentStyleAtWidth`。需要等当前屏幕或输入事件结束时，用 `schedule(wrapRunnable(task))` 排队。点击已排版的公告文本时，用 `StringSplitter.stringWidth` 累加带样式字形的宽度，使行内图标也参与命中。
- 隔离 26.1.2 客户端验证主菜单自动公告时，将该实例的 `onboardAccessibility` 设为 `false`，否则游戏先停在辅助功能引导。验证 SHBUI 滑杆的方向键操作前，先给滑杆焦点并按原版输入模式进入调整状态。

- 更新公告的 `<!-- lang:en -->` 分区应保留正文中的 `<details>` 与 `<summary>`。只解开包住整段英文的旧语言切换外层，否则新版公告中的中文和英文折叠都会丢失。

- 离线验收公告位图字体时，Forge 1.20.1 的 `GlyphProviderDefinition.CODEC` 在 NeoForge 1.21.1 中不可用。两端可用 `BitmapProvider.Definition.CODEC.codec()` 读取位图定义，再用原版加载器检查字形宽度与 SHBUI 贴图资源。

- Git Bash 调用 Windows 命令时，MSYS 可能把 `tasklist /FI` 的选项转换成路径；可为该命令设置 `MSYS_NO_PATHCONV=1`。若 PATH 中的 Codex `rg` 在 Git Bash 下无法执行，先改用可执行的 Windows `rg.exe` 或其他只读查找方式。

- NeoForge 目录从 `neoforge` 改名为 `neoforge-1.21.1` 后，除批处理构建入口外，还要同步 26.1.2 的共享源码和资源路径，以及 1.21.1 使用的同级 SHBUI JAR 路径；分别无额外路径参数重跑两端构建。

- SHCLIB 提高 SHBUI 依赖下限时，核对对应加载器的上游版本配置和 CI 固定提交。SHBUI 的 NeoForge 1.21.1 版本由该模块的 `gradle.properties` 单独定义。配置对齐后重建 JAR，核对文件名和 `META-INF/neoforge.mods.toml` 中的版本，再从 `build-all.bat` 验证默认依赖选择。

- 多个 Codex 聊天共用工作区时，共享 Java 源码和 SHBUI 本地 JAR 可能暂处于接口迁移的中间状态。确认相关改动与依赖构建完成后再验证消费方，不能用迁移前的编译结果代表最终工作区。

- Minecraft 26.1.2 的 `ServerPlayer` 不再提供旧版的 `getServer()`；跨版本服务端线程检查应由平台实现分别通过旧版 `player.getServer()` 和新版 `player.level().getServer()` 获取服务器。
- 多来源物品扫描中，饰品栏或背包读取不完整也可能隐藏背包及无线终端。快照需要把不完整状态传播到依赖其发现过程的可用来源，不能将这些来源误报为未找到。
- Forge 1.20.1 的 `FriendlyByteBuf.writeBoolean` 返回 Netty `ByteBuf`；写完布尔值后重新使用原 `FriendlyByteBuf` 写 VarInt，不能继续链式调用 `writeVarInt`。
- Neo ECO AE 21.2.17 的 `NEComputationCluster.getActiveCPUCount()` 在联网时汇总整个运算网络；逐台 HUD 使用 `getActiveCPUs().size()` 表示该机器本地活动 CPU。

- 查询正在运行的 Minecraft JVM 时，完整启动参数可能含访问令牌；应只检查进程存在性或先在本地过滤所需非敏感字段，绝不将完整命令行写入工具输出。
- 多个聊天同时构建同一 NeoForge 输出目录会导致 Gradle 清理与写入冲突；等待其他构建结束后串行重跑。Minecraft 26.1.2 的 `AbstractWidget` 自定义绘制实现应使用 `extractWidgetRenderState`。

- 在 `Minecraft.setScreen` 触发的屏幕 `init` 中同步打开 UUK 页面，会在原屏幕切换尚未完成时挂载，触发 `A UI tree can only mount on the active native Screen`。将切换排队到当前切屏完成之后，并用实际客户端复验。

- Gradle 的自定义 `JavaExec` 任务可能使用运行 Gradle 的 Java 17，而项目源码由 Java 21 或 25 工具链编译；应显式设置 `javaLauncher` 为项目工具链，再运行测试。

- 当前 Windows 命令工具即使指定 Git Bash 也可能误触发 WSL 占位程序；可通过 Node 的 `execFile` 显式启动 `C:\Program Files\Git\bin\bash.exe`，继续使用 Git Bash。
- 核对公开发布需求时，Git 标签、同名本地 JAR 和 CurseForge 发行包可能并非同一构建。SHCLIB 0.3.0 的前置版本应从公开 JAR 的 `META-INF/*mods.toml` 读取。若 CurseForge 的 `edge.forgecdn.net` 下载超时或续传失败，可用相同文件路径从 `mediafilez.forgecdn.net` 下载后再核对。

- Forge 目录迁移为 `forge-1.20.1` 后，根目录 `build-all.bat` 仍指向旧的 `forge` 会在启动构建前报找不到路径；迁移目录时应同步检查批处理入口。

- 百工转盘的上下槽和两侧槽在矮窗口仍可能同时挤进中心区域。按实际按钮边界验证宽高组合，并在纵向间距不足时把上下槽宽度限制到两侧槽之间，给动效位移也预留边距。

- 百工的 NeoForge 26.1.2 物品类与 1.21.1 的导入列表不同。跨版本加入共同设置回调时，应分别确认版本替换类已导入 FMLCommonSetupEvent，再构建三个目标。

- NeoForge 26.1.2 的 DeferredRegister.Blocks.registerBlock 对显式方块属性接收 Supplier 或 UnaryOperator。共用代码需要在 26.1.2 传属性工厂而不是直接传实例。

- 百工目视传送按玩家当前 yaw/pitch 生成服务端射线。LivingEntity 的 pick 可能沿头部插值角度射线，在玩家刚转身时会指向旧朝向。测试 NeoForge 瞬移时 FakePlayer 的连接会吞掉 teleport，需为测试玩家提供能更新坐标的替代方法；验证受伤则要清除其出生无敌时间。
- Minecraft 26.1.2 的实体类型标签通过 builtInRegistryHolder().is(tag) 查询。
- NeoForge 26.1.2 构建使用 1.21.1 的 `NeoForgeJeiOrderableNetwork` 时，`ServerPlayer.canInteractWithBlock(BlockPos, int)` 无法解析；跨版本共享调用前应核对对应版本的实际 API。
- 共用 UUK 页面调用 `UiScreenBuilder.returnFocus` 会在 NeoForge 26.1.2 编译失败，该版本把方法放在 `UiScreen` 上。可在三端共用的 `onCloseRequest` 中返回父页面，并在父页面重建后恢复焦点。
- Windows 中文系统的 Python 默认文本编码可能是 GBK。运行读取 UTF-8 语言文件的 `tools/verify_fake_fumo.py` 时使用 `python -X utf8`，避免把解码失败误判为资源格式错误。
- Forge 1.20.1 的方块实体更新包会把空 CompoundTag 转成 null，NeoForge 1.21.1 的客户端会直接跳过空标签。同步 Fumo 取下物品时，在这两端显式发送空的 `held_item`，让客户端清除旧物品。
- NeoForge 1.21.1 隔离客户端如果在早期窗口接管时遇到 `UnionFileSystemProvider` 的 `FileSystemNotFoundException`，可在隔离实例的 `config/fml.toml` 设置 `earlyWindowControl = false` 后重试。后台自动验收同时关闭失焦暂停，避免单人世界停止滴答。
- Fumo 展示模组方块时，优先从实际物品堆解析三维物品模型和渲染层。仅有平面图标的方块仍需要方块模型。ExtendedAE 鱼大实测模型高 20.5 个单位，选取框为 16；放大选取框无法验证缩小后的手持模型，需在持物位置检查实际渲染。
- Create 6 的动力方块实体引用内嵌在运行包中的 Ponder API。开发期显式加入 Ponder 的 `compileOnly` 依赖。ForgeGradle 在 `fg.deobf(...)` 的配置闭包内关闭传递依赖，避免 Ponder 的 Flywheel 运行时坐标使整个反混淆配置解析失败。
- 垃圾桶安装模块走 SHBUI 面板内的四个服务端容器槽。原版槽位负责实际物品转移、堆叠校验和存档同步，UUK 提供外观与控件。用户在首轮设计后明确了这个安装入口。
- 垃圾桶应力模块的独立图标需要引用原版的具体钟表帧 `minecraft:item/clock_00`。原版资源包含分帧贴图，`minecraft:item/clock` 不是有效贴图路径。
- 按素面方桶的参考图简化垃圾桶时，桶身和闭合薄盖各用一个长方体，压纹与倒角画入贴图。桶身宽深不等时，南北与东西的碰撞盒应随方块状态交换 X、Z，并对照导出模型验算尺寸。
- PCL 的 NeoForge 1.21.1 实例曾加载同名 0.4.1 旧包，模型仍含 216 个几何元素。遇到游戏与 Blockbench 外观不一致时，从启动日志定位实际 `mods` 目录，直接比对已加载 JAR 中的模型和贴图。客户端完全退出后再备份并替换档案，避免在游戏运行中改动已加载的 JAR。
- NeoForge 1.21.1 隔离开发客户端使用当前 SHBUI 1.0.11 构建时，`GuiTextureBlendMixin` 注入 `ShaderInstance` 的回调组可能在初始化阶段失败。验收垃圾桶时，通过 `-PshBetterUiJar` 指向仅在测试目录内关闭该注入的副本，保留其余 UUK 依赖。正式 SHBUI 产物仍需单独复验。
- Forge 1.20.1 的服务端玩家网络连接使用 `player.connection.connection`，NeoForge 两端用 `player.connection.getConnection()`。跨版本加可选网络包时，沿用各端现有的连接查询和频道协商检查。
- Forge 1.20.1 开发客户端加载 Curios 5.14.1 时，若 `AccessorEntity` 找不到 `f_19803_`，在隔离启动配置打开 `mixin.env.remapRefMap`，并把 `mixin.env.refMapRemappingFile` 指向该模块的 `build/createSrgToMcp/output.srg`。本次用此配置通过 Fumo 头饰测试。
- 世界标记和玩家 HUD 的折射底板应使用 UUK 的 CLEAR 光学材质。通用弹窗的高吸收底色会遮掉雨线和地形细节。Forge 1.20.1 与 NeoForge 1.21.1 的信标应在同一批次取样场景，NeoForge 26.1.2 则沿用 GUI 提取器的共享背景快照。
