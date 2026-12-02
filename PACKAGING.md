# My2FAuth 标准打包与 GitHub Release 发布流程

本文档是 My2FAuth 的唯一标准打包说明，供开发者和后续 Agent 执行。所有命令均以 Windows PowerShell 为准，并假设仓库位于：

```text
C:\Users\zhouyuan\Desktop\Project\Code\My2FAuth
```

## 1. 打包类型与授权边界

| 用户用语 | 实际操作 | 是否生成安装包 | 是否访问 GitHub | 是否更新线上 updater |
| --- | --- | --- | --- | --- |
| dev 包、debug 包、本地验证包 | Tauri debug build | 否，仅生成可双击 EXE | 否 | 否 |
| 正式包、线上包 | Tauri release build | 是，生成 NSIS 和 MSI | 仅在用户同时要求发布时 | 仅在发布 GitHub Release 时 |
| 发布到 GitHub、推送 Release | 完整正式发布流程 | 是 | 是 | 是 |

除非用户明确要求正式发布，否则不得创建 Git tag、推送代码、创建 GitHub Release 或修改线上 `latest.json`。

## 2. 项目固定信息

- GitHub 仓库：`https://github.com/ywainzh/My2FAuth`
- 默认分支：`main`
- Windows updater endpoint：`https://github.com/ywainzh/My2FAuth/releases/latest/download/latest.json`
- updater 平台键：`windows-x86_64`
- updater 使用的安装包：NSIS `My2FAuth_<version>_x64-setup.exe`
- Tauri 配置：`src-tauri/tauri.conf.json`
- Rust 配置：`src-tauri/Cargo.toml`
- 前端配置：`frontend/package.json`
- updater 清单生成脚本：`scripts/generate-latest-json.ps1`

当前 Tauri 配置会构建 `nsis`、`msi`，并通过 `createUpdaterArtifacts: true` 生成 `.sig` 文件。

> `.sig` 是 Tauri updater 校验签名，不是 Windows Authenticode 代码签名。没有 Authenticode 证书时，Windows SmartScreen 仍可能显示未知发布者提示。

## 3. 通用准备与检查

进入仓库：

```powershell
$Repo = 'C:\Users\zhouyuan\Desktop\Project\Code\My2FAuth'
Set-Location -LiteralPath $Repo
```

检查工具链：

```powershell
node --version
npm --version
rustc --version
cargo --version
.\frontend\node_modules\.bin\tauri.cmd --version
git --version
gh --version
```

如果前端依赖尚未安装：

```powershell
npm --prefix frontend install
```

检查工作区，保护用户已有改动：

```powershell
git status --short
git diff --stat
git remote -v
```

不得使用 `git reset --hard`、`git checkout -- .`、`git clean -fd`，也不得把无关改动混入发布提交。

## 4. dev/debug 包

### 4.1 构建前验证

```powershell
npm --prefix frontend run build
cargo test --manifest-path .\src-tauri\Cargo.toml
```

### 4.2 构建可双击运行的 debug EXE

必须运行完整 Tauri debug build，并通过临时配置文件覆盖前端构建命令。不要把 JSON 字符串直接作为 `--config` 参数传给 Windows 下的 Tauri CLI，否则内部双引号可能被命令行参数解析剥离：

```powershell
$BuildOverridePath = Join-Path ([IO.Path]::GetTempPath()) 'my2fauth-tauri-build.override.json'
$BuildOverride = @{
  build = @{
    beforeBuildCommand = 'npm run build'
  }
} | ConvertTo-Json -Depth 3

try {
  Set-Content -LiteralPath $BuildOverridePath -Value $BuildOverride -Encoding utf8NoBOM

  & .\frontend\node_modules\.bin\tauri.cmd build `
    --debug `
    --no-bundle `
    --config .\src-tauri\tauri.conf.json `
    --config $BuildOverridePath

  if ($LASTEXITCODE -ne 0) { throw 'Tauri debug build failed' }
} finally {
  Remove-Item -LiteralPath $BuildOverridePath -Force -ErrorAction SilentlyContinue
}
```

不得用裸 `cargo build` 代替。裸构建的程序可能尝试连接 `127.0.0.1:1420`，依赖正在运行的 Vite 开发服务器，不能作为交付给用户的 debug 包。

`cargo test`、`cargo build`、`cargo check` 必须全部在本节之前完成。Tauri debug build 必须是最后一个写入 `target\debug\my2fauth.exe` 的 Cargo 命令；构建后再次运行 Cargo 命令会覆盖该 EXE，使其重新连接 `127.0.0.1:1420`。

### 4.3 验证与交付

```powershell
$DebugExe = Join-Path $Repo 'src-tauri\target\debug\my2fauth.exe'
if (-not (Test-Path -LiteralPath $DebugExe)) {
  throw "Debug executable not found: $DebugExe"
}

Get-Item -LiteralPath $DebugExe | Select-Object FullName, Length, LastWriteTime
Get-FileHash -LiteralPath $DebugExe -Algorithm SHA256
& .\scripts\test-dev-package.ps1 -ExecutablePath $DebugExe
```

桌面验证规则：

- 默认不得启动 Codex Computer Use、ORCA 或其他桌面自动化工具。
- 必须运行 `test-dev-package.ps1`，短暂启动并关闭 EXE，确认窗口正常响应且未连接 `127.0.0.1:1420`。
- 烟测不检查具体界面内容；布局和交互仍由用户手动确认。
- 只有用户明确要求桌面自动检查时，才可启动 Computer Use、ORCA 或同类工具。

用户收到后手动双击确认：

1. 未启动 Vite 时应用仍可正常打开。
2. 本次改动可见且核心操作可用。
3. 没有空白页、资源丢失或启动即崩溃。

给用户的标准回复必须包含可点击路径和更新时间：

```markdown
[打开 dev/debug 包](C:/Users/zhouyuan/Desktop/Project/Code/My2FAuth/src-tauri/target/debug/my2fauth.exe)
```

dev/debug 构建到此结束，不上传 GitHub，不生成 Release，不覆盖线上 `latest.json`。

## 5. 正式包与 GitHub Release

只有用户明确要求“正式包”或“发布到 GitHub”时执行本节。

### 5.1 发布前状态检查

```powershell
git fetch origin --tags
git status --short
git branch --show-current
git rev-parse HEAD
git rev-parse origin/main
```

要求：

- 发布分支为 `main`。
- 需要发布的功能已经验证并提交。
- 工作区没有未确认或无关改动。
- 本地 `main` 与 `origin/main` 的差异已经明确。
- 目标版本号和 tag 在本地、远端及 GitHub Release 中均不存在。

设置本次版本。版本值不带 `v`，tag 带 `v`：

```powershell
$Version = '0.1.4'
$Tag = "v$Version"
$RepoSlug = 'ywainzh/My2FAuth'
```

检查版本是否已占用：

```powershell
if (git tag --list $Tag) { throw "Local tag already exists: $Tag" }
if (git ls-remote --tags origin "refs/tags/$Tag") { throw "Remote tag already exists: $Tag" }
```

### 5.2 更新并核对版本号

以下文件的版本必须完全一致：

1. `frontend/package.json`
2. `src-tauri/tauri.conf.json`
3. `src-tauri/Cargo.toml` 中 `[package]` 的 `version`
4. `src-tauri/Cargo.lock` 中 `name = "my2fauth"` 对应的 `version`

修改前三个文件后运行 Cargo 命令，让 `Cargo.lock` 自动同步：

```powershell
cargo check --manifest-path .\src-tauri\Cargo.toml
```

版本一致性检查：

```powershell
$FrontendVersion = (Get-Content .\frontend\package.json -Raw | ConvertFrom-Json).version
$TauriVersion = (Get-Content .\src-tauri\tauri.conf.json -Raw | ConvertFrom-Json).version
$CargoVersion = (Select-String -Path .\src-tauri\Cargo.toml -Pattern '^version\s*=\s*"([^"]+)"' | Select-Object -First 1).Matches.Groups[1].Value
$LockVersion = (Select-String -Path .\src-tauri\Cargo.lock -Pattern '^name = "my2fauth"$' -Context 0,1).Context.PostContext[0] -replace '^version = "([^"]+)"$', '$1'

$Versions = @(@($FrontendVersion, $TauriVersion, $CargoVersion, $LockVersion) | Select-Object -Unique)
if ($Versions.Count -ne 1 -or $Versions[0] -ne $Version) {
  throw "Version mismatch: frontend=$FrontendVersion tauri=$TauriVersion cargo=$CargoVersion lock=$LockVersion expected=$Version"
}
```

### 5.3 完整测试

```powershell
npm --prefix frontend run build
cargo test --manifest-path .\src-tauri\Cargo.toml
```

如果任何命令失败，停止发布，不创建 tag，不上传资产。

### 5.4 updater 私钥要求

正式构建必须使用与 `src-tauri/tauri.conf.json` 中 `plugins.updater.pubkey` 配对的现有私钥。当前 Windows 发布机已将私钥保存为用户级环境变量：

- `TAURI_SIGNING_PRIVATE_KEY`

`TAURI_SIGNING_PRIVATE_KEY_PASSWORD` 是 Tauri 约定的可选密码变量。当前 My2FAuth updater 私钥由 `signer generate --ci` 生成，密码为空，因此不持久化该变量；正式构建时在当前进程中显式设为空字符串。

用户级环境变量不会自动注入已经运行中的 PowerShell、Codex 或其他 Agent 进程。每次正式构建前必须从 User scope 加载私钥到当前进程，并只检查状态，不得输出变量值：

```powershell
$env:TAURI_SIGNING_PRIVATE_KEY = [Environment]::GetEnvironmentVariable(
  'TAURI_SIGNING_PRIVATE_KEY',
  'User'
)
$env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD = ''

if ([string]::IsNullOrWhiteSpace($env:TAURI_SIGNING_PRIVATE_KEY)) {
  throw 'Missing user environment variable TAURI_SIGNING_PRIVATE_KEY'
}

[pscustomobject]@{
  Variable = 'TAURI_SIGNING_PRIVATE_KEY'
  Scope = 'User -> Process'
  Set = $true
  EncodedLength = $env:TAURI_SIGNING_PRIVATE_KEY.Length
}
```

私钥及密码不得打印、写入命令行参数、日志、临时脚本、项目文件、Git commit 或 GitHub Release。构建结束后可执行 `Remove-Item Env:TAURI_SIGNING_PRIVATE_KEY, Env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD -ErrorAction SilentlyContinue` 清理当前进程副本；这不会删除 User scope 中持久化的私钥。

私钥缺失时必须停止并请求用户提供安全的凭据注入方式。不得临时生成新 updater 密钥，否则新签名会与应用内置公钥不匹配，线上更新必然失败。

### 5.5 构建正式安装包和 updater 签名

```powershell
$BuildOverridePath = Join-Path ([IO.Path]::GetTempPath()) 'my2fauth-tauri-build.override.json'
$BuildOverride = @{
  build = @{
    beforeBuildCommand = 'npm run build'
  }
} | ConvertTo-Json -Depth 3

try {
  Set-Content -LiteralPath $BuildOverridePath -Value $BuildOverride -Encoding utf8NoBOM

  & .\frontend\node_modules\.bin\tauri.cmd build `
    --bundles nsis,msi `
    --config .\src-tauri\tauri.conf.json `
    --config $BuildOverridePath `
    --ci

  if ($LASTEXITCODE -ne 0) { throw 'Tauri release build failed' }
} finally {
  Remove-Item -LiteralPath $BuildOverridePath -Force -ErrorAction SilentlyContinue
}
```

定义并检查 4 个 Tauri 产物：

```powershell
$BundleDir = Join-Path $Repo 'src-tauri\target\release\bundle'
$Nsis = Join-Path $BundleDir "nsis\My2FAuth_${Version}_x64-setup.exe"
$NsisSig = "$Nsis.sig"
$Msi = Join-Path $BundleDir "msi\My2FAuth_${Version}_x64_en-US.msi"
$MsiSig = "$Msi.sig"

$RequiredArtifacts = @($Nsis, $NsisSig, $Msi, $MsiSig)
$MissingArtifacts = @($RequiredArtifacts | Where-Object { -not (Test-Path -LiteralPath $_) })
if ($MissingArtifacts.Count -gt 0) {
  throw "Missing release artifacts: $($MissingArtifacts -join ', ')"
}

Get-Item -LiteralPath $RequiredArtifacts | Select-Object FullName, Length, LastWriteTime
Get-FileHash -LiteralPath $Nsis, $Msi -Algorithm SHA256
```

### 5.6 生成 `latest.json`

`latest.json` 必须指向同一个 tag 下的 NSIS 安装包，并使用 NSIS 的 `.sig` 内容：

```powershell
$InstallerName = Split-Path -Leaf $Nsis
$InstallerUrl = "https://github.com/$RepoSlug/releases/download/$Tag/$InstallerName"
$LatestJson = Join-Path $BundleDir 'latest.json'
$UpdateNotes = '填写本版本用于应用内更新弹框的简短说明。'

& .\scripts\generate-latest-json.ps1 `
  -Version $Version `
  -InstallerUrl $InstallerUrl `
  -SignaturePath $NsisSig `
  -OutputPath $LatestJson `
  -Notes $UpdateNotes
```

检查清单内容：

```powershell
$Manifest = Get-Content -LiteralPath $LatestJson -Raw | ConvertFrom-Json
$ExpectedSignature = (Get-Content -LiteralPath $NsisSig -Raw).Trim()
$Platform = $Manifest.platforms.'windows-x86_64'

if ($Manifest.version -ne $Version) { throw 'latest.json version mismatch' }
if ($Platform.url -ne $InstallerUrl) { throw 'latest.json installer URL mismatch' }
if ($Platform.signature -ne $ExpectedSignature) { throw 'latest.json signature mismatch' }
```

最终应有 5 个 Release 资产：

```text
My2FAuth_<version>_x64-setup.exe
My2FAuth_<version>_x64-setup.exe.sig
My2FAuth_<version>_x64_en-US.msi
My2FAuth_<version>_x64_en-US.msi.sig
latest.json
```

### 5.7 创建发布提交和 tag

先再次检查差异。只暂存本次发布需要的文件，不使用不加区分的 `git add -A`：

```powershell
git status --short
git diff --check
git diff -- frontend/package.json src-tauri/tauri.conf.json src-tauri/Cargo.toml src-tauri/Cargo.lock

git add -- frontend/package.json src-tauri/tauri.conf.json src-tauri/Cargo.toml src-tauri/Cargo.lock
git commit -m "Release $Version"
git tag -a $Tag -m "My2FAuth $Tag"
```

如果功能改动尚未提交，应先按实际范围创建功能提交，再创建版本发布提交。不得遗漏需要发布的代码，也不得顺手提交用户的无关文件。

### 5.8 使用匹配仓库所有者的 token 推送 Git

认证规则：

- `github.com/ywain-zh/...` 使用 `GITHUB_TOKEN`。
- `github.com/ywainzh/...` 优先使用 `GH_TOKEN_YWAINZH`，缺失时回退到 `GITHUB_TOKEN_YWAINZH`。
- 禁止打印 token、把 token 写入文件、提交 token，或把 token 嵌入 remote URL。
- HTTPS 推送必须通过单条 Git 命令的 `http.https://github.com/.extraheader` 注入凭据。

本仓库属于 `ywainzh`，标准推送命令为：

```powershell
$GitHubToken = if ($env:GH_TOKEN_YWAINZH) {
  $env:GH_TOKEN_YWAINZH
} elseif ($env:GITHUB_TOKEN_YWAINZH) {
  $env:GITHUB_TOKEN_YWAINZH
} else {
  throw 'Missing GH_TOKEN_YWAINZH/GITHUB_TOKEN_YWAINZH'
}

$AuthBytes = [Text.Encoding]::ASCII.GetBytes("x-access-token:$GitHubToken")
$AuthHeader = [Convert]::ToBase64String($AuthBytes)

try {
  git -c "http.https://github.com/.extraheader=AUTHORIZATION: basic $AuthHeader" push origin main $Tag
  if ($LASTEXITCODE -ne 0) { throw 'Git push failed' }
} finally {
  Remove-Variable GitHubToken, AuthBytes, AuthHeader -ErrorAction SilentlyContinue
}
```

如果 GitHub 返回 `403 Permission denied to <account>`，核对 remote 所有者和 token 所属账号，切换到匹配的环境变量后重试；不得把 token 输出到终端排查。

### 5.9 创建 GitHub Release 并上传 5 个资产

设置 `gh` 使用匹配账号的 token：

```powershell
if ($env:GH_TOKEN_YWAINZH) {
  $env:GH_TOKEN = $env:GH_TOKEN_YWAINZH
} elseif ($env:GITHUB_TOKEN_YWAINZH) {
  $env:GH_TOKEN = $env:GITHUB_TOKEN_YWAINZH
} else {
  throw 'Missing GH_TOKEN_YWAINZH/GITHUB_TOKEN_YWAINZH'
}
```

准备面向用户的 Release Notes，然后一次性创建正式 Release：

```powershell
$ReleaseNotes = @'
## 更新内容

- 填写本版本的重要变化。
- 填写主要修复和兼容性说明。
'@

try {
  gh release create $Tag `
    $Nsis `
    $NsisSig `
    $Msi `
    $MsiSig `
    $LatestJson `
    --repo $RepoSlug `
    --verify-tag `
    --title "My2FAuth $Tag" `
    --notes $ReleaseNotes

  if ($LASTEXITCODE -ne 0) { throw 'GitHub Release creation failed' }
} finally {
  Remove-Item Env:GH_TOKEN -ErrorAction SilentlyContinue
}
```

不要创建 draft 后长期搁置，因为 updater endpoint 只读取 GitHub 的最新正式 Release。不要在未检查 Release 状态前使用 `--clobber` 覆盖线上资产。

### 5.10 发布后验证

重新设置 `GH_TOKEN` 后检查 GitHub Release：

```powershell
if ($env:GH_TOKEN_YWAINZH) {
  $env:GH_TOKEN = $env:GH_TOKEN_YWAINZH
} elseif ($env:GITHUB_TOKEN_YWAINZH) {
  $env:GH_TOKEN = $env:GITHUB_TOKEN_YWAINZH
}

try {
  gh release view $Tag `
    --repo $RepoSlug `
    --json tagName,name,isDraft,isPrerelease,publishedAt,url,assets

  $OnlineManifest = Invoke-RestMethod -Uri "https://github.com/$RepoSlug/releases/latest/download/latest.json"
  if ($OnlineManifest.version -ne $Version) {
    throw "Online latest.json version mismatch: $($OnlineManifest.version)"
  }
  if ($OnlineManifest.platforms.'windows-x86_64'.url -ne $InstallerUrl) {
    throw 'Online latest.json URL mismatch'
  }
} finally {
  Remove-Item Env:GH_TOKEN -ErrorAction SilentlyContinue
}
```

最终人工验证：

1. Release 是正式发布，`isDraft=false`、`isPrerelease=false`。
2. tag 指向预期提交。
3. 5 个资产名称、版本号和下载链接正确。
4. 在线 `latest.json` 可直接访问，内容为新版本。
5. 用上一版本应用执行“检查更新”，能够发现新版本、下载并通过签名校验。
6. 下载 NSIS 安装包并至少完成一次安装/升级冒烟测试。

## 6. 失败处理

- **测试或构建失败**：停止发布，修复后从测试步骤重新开始。
- **缺少 `.sig`**：检查 updater 私钥环境变量；不得上传无签名安装包作为在线更新资产。
- **签名校验不一致**：重新使用既有配对私钥构建，不得修改应用内公钥迁就错误签名。
- **Git push 失败**：保留本地提交和 tag，修正认证后重试；不要重写或强推远端历史。
- **Release 创建失败**：先用 `gh release view $Tag` 判断是否已创建或部分上传，再决定补传；不要直接删除或覆盖线上 Release。
- **线上 updater 无法连接**：依次检查 Release 是否为正式发布、`latest.json` 是否存在、endpoint 是否可访问、JSON 平台键/URL/签名是否正确。

任何涉及删除 tag、删除 Release、覆盖线上资产、回退已发布版本的操作都属于破坏性操作，必须得到用户明确授权后执行。

## 7. Agent 完成报告模板

### dev/debug 包

```text
dev/debug 包已完成：
- 前端构建：通过
- Rust 测试：通过（填写数量）
- Tauri debug build：通过
- 产物：<绝对路径>
- 更新时间：<时间>
- SHA256：<摘要>
```

### GitHub Release

```text
My2FAuth v<version> 已正式发布：
- 前端构建：通过
- Rust 测试：通过（填写数量）
- NSIS / MSI / updater 签名：已生成并核对
- Git 提交与 tag：<commit> / v<version>
- GitHub Release：<URL>
- 在线 latest.json：版本与签名链接核对通过
- 安装/更新冒烟测试：<结果>
```

报告不得包含任何 token、私钥、私钥密码或完整签名私钥内容。
