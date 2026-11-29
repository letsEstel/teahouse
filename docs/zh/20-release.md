# 第 20 章　发布

上一章：[三种语言和示例](19-i18n.md) · 下一章：[结语](21-coda.md)

安卓 App 每次更新，都要用同一把钥匙签名。为什么换一把签名钥匙，就等于逼所有人重新入座？

## 一把钥匙，两层意思

安卓只允许"同一把钥匙签的新版本"覆盖安装旧版本。换了钥匙，新版本装不上去，只能先卸载旧的。

卸载会删掉 App 的数据，其中就有设备钥匙（第 5 章）。设备钥匙没了，这台手机就不再是你：座位表上记着的是旧钥匙。没有第二台设备的人，只能请东家重新邀请。

所以签安装包的那把钥匙，实际上守着每个人的座位。它放在仓库外面（本机 `~/.config/teahouse/android.jks`，CI 里是 GitHub 的 Secrets），所有安卓包，nightly 的、本机打的，都用它签。它的证书指纹是：

```text
7b4848838eec36757c71729c215d40aac53f3cb8b6363ab74aae727f089e8294
```

## 代码精读

<!-- 摘自 .github/workflows/app.yml -->
```sh
          CERT=$("$BT/apksigner" verify --print-certs teahouse-arm64.apk | sed -n 's/.*certificate SHA-256 digest: //p' | head -n1)
          echo "certificate SHA-256: $CERT"
          if [ "$CERT" != "$EXPECTED_CERT" ]; then
            echo "::error::signed with the wrong key (got $CERT, expected $EXPECTED_CERT)"; exit 1
```

**这段在做什么**：CI 打完安卓包，读出它的签名证书指纹，和写死在工作流里的那一串比。不一样就失败，这个包不会发布到 nightly。

**为什么这样写**：最危险的情况不是"签不了名"，而是"签了，但用错了钥匙"：比如 Secrets 被误删，某个脚本好心地临时生成一把新钥匙。那样的包能装、能用，直到用户发现覆盖安装失败，卸载了旧版，丢了座位。所以 CI 没有这两个 Secrets 时直接失败，从不临时生成钥匙，并且每次都核对指纹。

## 版本号和代号

茶馆用语义化版本 `主.次.修订`：

| 改了什么 | 升哪一位 |
|---|---|
| 只修问题 | 修订号：0.1.0 → 0.1.1 |
| 加功能，旧的包厢和客户端照常能用 | 次版本：0.1.1 → 0.2.0 |
| 不兼容：旧客户端连不上新 relay，仓库结构或座位表格式变了 | 主版本 |

0.x 阶段，次版本也可以带不兼容的改动，但发布说明里必须写清楚，并告诉大家要不要先升级 relay。界面、引擎、relay 用同一个版本号。

每一代有一个代号，是一种茶，只用拉丁字母写：这一代是 **Anji**（安吉白茶），App 图标就是一芽二叶。

版本号和代号的唯一来源是 `app/package.json`：

<!-- 摘自 app/package.json -->
```json
  "version": "0.1.0",
  "codename": "Anji",
```

升版本时，`Cargo.toml`、`app/src-tauri/Cargo.toml`、`app/src-tauri/tauri.conf.json` 里的 `version` 要跟着一起改。

## 两种发布

| | nightly | 正式发布 |
|---|---|---|
| 什么时候 | 每次合并进 `main`，CI 自动打包 | 打一个标签 `v0.1.0` |
| 文件名 | 固定不变：`teahouse-android-arm64.apk`、`teahouse-windows-x64-setup.exe`、`teahouse-engine-cli-windows-x64.exe`、`teahouse-relay-linux-x86_64.tar.gz` | 带版本和代号：`teahouse-0.1.0-anji-arm64.apk` |
| 链接 | README 里的下载链接一直指向它们 | 每个版本一页 |

nightly 的文件名不变，所以 README 和本书里的下载链接永远有效。

升级的顺序：**先升 relay，再让大家装新客户端。** 告诉大家：直接覆盖安装，不要卸载。

## 现在还不行的

正式发布还没有自动化：CI 现在只发 nightly，打标签不会触发构建。第一次正式发布（`v0.1.0`）之前，要给 `app.yml` 加一个"打标签就构建、按版本命名、上传"的任务。

## 练习

下载 nightly 的 `teahouse-android-arm64.apk`，在一台装了 Android SDK 的电脑上：

```sh
apksigner verify --print-certs teahouse-android-arm64.apk
```

**结果**：`certificate SHA-256 digest` 那一行，就是上面那一串 `7b4848…8294`。

## 小结

**一个词**：同一把钥匙。

**一句话**：签安装包的钥匙守着每个人的座位，所以永远不换，每次都核对。

**一段话**：安卓只认同一把钥匙签的更新，而卸载会带走设备钥匙（前提）。所以所有安卓包都用仓库外的同一把钥匙签名，CI 缺钥匙就失败、签错了就失败；版本号只有一个来源；nightly 的文件名固定，正式版本带版本和代号（设计）。于是更新永远是一次覆盖安装，没人会因为升级丢掉座位；而"先升 relay、再升客户端"让新旧两边总能说上话（意味着）。

**本章新词**：签名钥匙 signing key · 证书指纹 · 覆盖安装 · 语义化版本 SemVer · 代号 codename · nightly
