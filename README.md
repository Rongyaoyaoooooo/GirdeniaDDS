# GirdeniaDDS

**面向 RG DDS 双屏掌机的 Pocket Native Android 分支**

An Android fork of [Pocket Native](https://github.com/whovian64/pocket-native) for the RG DDS, with dual displays, per-game input timing and frame queue recovery.

[低延迟设计与 RG DDS 实测](docs/rgdds-latency.md) · [上游说明](README.upstream.md) · [许可证](LICENSE)

## 当前状态

项目基于 [Pocket Native v0.6.6](https://github.com/whovian64/pocket-native/tree/v0.6.6)。开发从 RG DDS 上的本地实验版迁入独立 Android 应用。公开仓库提供源码与文档，不提供游戏、重编译后的游戏模块、存档、密钥或预装游戏的 APK。

| 功能 | 默认行为 |
| --- | --- |
| 双屏与触控 | 上屏显示主画面，下屏独立显示并接收触摸。切回桌面时下屏先交还触摸，随后释放窗口 |
| 实体手柄 | 默认隐藏虚拟按键。匹配配置的游戏申请及时派发输入，轻点保留到首次采样 |
| 帧同步 | 按上屏刷新节奏微调采样时机。持续积压才请求恢复，稀疏出画不触发恢复 |
| 单款开关 | 长按已匹配的游戏，可在低延迟与标准时序间切换。完全退出游戏后重启生效 |

**实机结果来自本地实验版。** 在《新超级马力欧兄弟 2》1-1 固定位置，松键到游戏前端读到释放的中位数从 23.62 ms 降到 7.08 ms。按下到达起跳画面判定点从 91.21 ms 降到 85.36 ms。两项测量起止点不同。其他六款已在实验版验证启动和双屏，未做同等延迟测量。详见[测试条件与局限](docs/rgdds-latency.md)。

## 在 Android 上使用

1. 安装自己的构建。在 **Device** 中保持 **Bottom on the second**，使用横屏、实体手柄。插帧默认关闭。
2. 通过 **Add game** 导入自行构建的文件夹或包，也可通过 **Build games** 处理自己的游戏数据。参见[上游入门文档](START_HERE.md)的构建和导入部分。
3. 游戏列表中的 **RG DDS · Low latency** 表示已匹配配置。长按后选 **Use standard timing** 可关闭，**Enable RG DDS low latency** 可恢复。未匹配的版本沿用标准时序。

独立版和原有本地整合版使用不同的包名和数据目录。不会自动迁移游戏、存档、桌面图标或接管已有启动入口。升级或迁移前请先备份存档。

## 从源码构建

在 Linux 或 WSL 中准备 Podman 或 Docker，按上游 [LLVM 构建脚本](kit/build-llvm.sh) 准备 Android LLVM 压缩包。构建脚本会核对版本与 SHA-256。

```sh
export LLVM_ZIP=/path/to/llvm-18.1.8-android.zip
bash scripts/android/build.sh --test
```

输出为 `build/GirdeniaDDS-test.apk`。测试包名为 `io.github.rongyaoyaoooooo.girdeniadds.test`。正式构建去掉 `--test`，按 [build.sh](scripts/android/build.sh) 传入自己的签名文件和口令。请把密钥放在仓库外。

仅验证配置选择与时序计算可使用 JDK 11+ 和 Rust，无需游戏数据。

```sh
mkdir -p build/tests
javac --release 11 -d build/tests \
  scripts/android/java/io/github/pocketnative/Girdenia.java \
  scripts/android/tests/ProfileTest.java
java -cp build/tests io.github.pocketnative.ProfileTest
rustc --edition 2021 --test engine/gpu/src/dds_timing.rs -o build/tests/timing
build/tests/timing
```

## 项目来源

感谢 fearkov、whovian 和 [Pocket Native 贡献者](CREDITS.md)。本分支沿用 [MIT 许可证](LICENSE)，第三方组件保留各自许可。GirdeniaDDS 是独立社区项目。提交兼容性报告时，请附设备、系统版本、游戏编号、测试场景和复现步骤，勿上传游戏文件、私钥或含个人信息的日志。
