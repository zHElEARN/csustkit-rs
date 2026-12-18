# csustkit-rs

csustkit-rs 是面向长沙理工大学校园服务的 Rust 库，通过 UniFFI 为 Rust、Swift 与 Kotlin 客户端提供可复用的网络层。

支持校园网直连与 WebVPN，覆盖统一身份认证、教务系统、网络教学平台、超星学习通、大学物理实验平台与校园卡六套业务系统，提供跨系统免登录，以及课表、成绩、考试、空闲教室、作业测验与宿舍电量等查询能力。

## 快速体验

安装 Rust 工具链后，在仓库根目录运行 Rust 交互示例：

```bash
cargo run --locked --example csustkit
```

进入「校园服务」后，选择校园网直连或 WebVPN，按提示完成统一认证，再选择要查询的服务。大物实验使用独立账号，也可以从主菜单直接进入。WebVPN 链接转换无需登录。

账号和密码可以在运行时输入，也可以设为环境变量或写入仓库根目录的 `.env` 文件：

```dotenv
CSUST_AUTHSERVER_USERNAME=统一认证用户名
CSUST_AUTHSERVER_PASSWORD=统一认证密码
CSUST_PHYSICS_EXPERIMENT_USERNAME=大物实验用户名
CSUST_PHYSICS_EXPERIMENT_PASSWORD=大物实验密码
```

Swift 和 Kotlin 也提供相同的交互示例，以下命令均在仓库根目录执行：

- **Swift**：需要 Apple 芯片的 Mac 和 Xcode。先用 `rustup target add aarch64-apple-darwin aarch64-apple-ios aarch64-apple-ios-sim` 安装目标，再运行 `./tools/build-swift-package.sh` 和 `swift run --package-path examples/swift csustkit-swift`。
- **Kotlin**：需要 JDK 17。运行 `./android/gradlew -p examples/kotlin run`，Gradle 会编译 Rust 库并生成 Kotlin 绑定。

## 接入项目

- **Rust**：在 `Cargo.toml` 中通过本地路径引入 `csustkit`，调用流程参考 [Rust 示例](examples/csustkit/main.rs)。
- **iOS / macOS**：执行 `./tools/build-swift-package.sh` 后，将仓库作为本地 Swift Package 添加并引入 `CSUSTKitRust`，支持 iOS 17+ 与 Apple 芯片的 macOS 14+。
- **Android**：配置 Android SDK、NDK 与 `cargo-ndk` 后，运行 `./android/gradlew -p android publishReleasePublicationToDistributionRepository` 生成本地 Maven 仓库 `android/build/maven`，在项目中引入 `com.zhelearn:csustkit-android:0.1.0` 并在创建会话前调用 `CsustKitAndroid.initialize(context)`，支持 Android 8.0+ 与 `arm64-v8a`。

## 相关项目

| 仓库 | 说明 |
| --- | --- |
| [CSUSTPlanet](https://github.com/zHElEARN/CSUSTPlanet) | 云岭星球 iOS、iPadOS 与 macOS 客户端 |
| [CSUSTPlanet-Android](https://github.com/zHElEARN/CSUSTPlanet-Android) | 云岭星球 Android 客户端 |
| [CSUSTKit](https://github.com/zHElEARN/CSUSTKit) | 长沙理工大学校园服务 Swift 库 |
| [csustkit-rs](https://github.com/zHElEARN/csustkit-rs) | 长沙理工大学校园服务 Rust 库 |
| [go-csust-planet](https://github.com/zHElEARN/go-csust-planet) | 云岭星球配套后端服务与管理后台 |
| [csust-planet-share](https://github.com/zHElEARN/csust-planet-share) | 云岭星球官网与多端下载分享页 |

## 贡献

欢迎为 csustkit-rs 做出贡献，你可以 Fork 本仓库，完成修改后提交 Pull Request。

如果你在使用过程中遇到问题或有改进建议，也欢迎提交 Issue。

## 许可证

本项目采用 [MIT License](LICENSE-MIT) 与 [Apache License 2.0](LICENSE-APACHE) 双重许可，你可以任选其一使用。

---

_免责声明: 本项目仅供学习与技术研究使用，请勿用于任何非法用途。在使用过程中请遵守学校相关网络安全规定。_
