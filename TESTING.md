# My2FAuth 测试说明

本文档说明 My2FAuth 的自动化测试、手动功能测试、桌面专项测试和覆盖率检查方式。

## 自动化测试

在项目根目录执行：

```powershell
cd src-tauri
cargo test
```

前端构建检查：

```powershell
cd frontend
npm run build
```

可选桌面 debug 构建验证：

```powershell
cd src-tauri
..\frontend\node_modules\.bin\tauri.cmd build --debug
```

当前自动化覆盖重点：

- HOTP：RFC 4226 Appendix D 官方向量，counter `0..9`，每条向量为独立测试。
- TOTP：RFC 6238 Appendix B 官方向量，SHA1/SHA256/SHA512，固定 timestamp、30 秒步长、8 位数字。
- 加密存储：默认明文、启用主密码后的密文字段、错误密码解密失败、改主密码后数据可读、关闭加密回写明文。
- 导入导出：2FAuth JSON round-trip、Google Authenticator migration protobuf、Aegis 明文 vault、Authy 本地导出形态、FreeOTP JSON。

## 手动测试账号

账户名：`test@example.com`

发行方：`My2FAuth-Test`

算法：SHA1，TOTP，30 秒步长，6 位数字

Secret：

```text
STXDYFJNRFPLPZWK6XGDAKM34RY4AHTH
```

otpauth URI：

```text
otpauth://totp/My2FAuth-Test:test%40example.com?secret=STXDYFJNRFPLPZWK6XGDAKM34RY4AHTH&issuer=My2FAuth-Test
```

扫码交叉验证：

- [ ] 将上方 URI 转成二维码并在 My2FAuth 中扫码导入。
- [ ] 在 Google Authenticator 中用“手动输入密钥”添加同一个 Secret。
- [ ] 同一时间窗口内逐位比对两个应用的 6 位验证码。
- [ ] 从 My2FAuth 导出 otpauth URI 或 2FAuth JSON，并用 Aegis 等工具验证能识别导入。

## 边界与异常测试

- [ ] Secret 为空或不是合法 Base32 时，导入/保存应给出明确错误，应用不能崩溃。
- [ ] 扫描模糊、损坏或不含二维码的图片，应显示清晰错误。
- [ ] 导入 500+ 条账户，检查预览、提交、内存占用和响应速度。
- [ ] HOTP 账户生成一次验证码后，counter 正确 +1 且重启后仍保持。
- [ ] 强制结束进程后重新打开，账户、分组、设置和加密状态不损坏。
- [ ] 主密码忘记时，界面应明确提示加密数据无法恢复。

## 桌面专项测试

- [ ] 冷启动耗时小于 1 秒，记录 CPU、内存、磁盘类型和 Windows 版本。
- [ ] 静置内存小于 100 MB，可用任务管理器或 `tasklist /FI "IMAGENAME eq my2fauth.exe"` 记录。
- [ ] 最小化到托盘后，从托盘恢复窗口，当前页面和账户状态保持正常。
- [ ] 开机自启开启/关闭后，重启 Windows 验证状态生效。
- [ ] 卸载应用后，确认 `%APPDATA%\My2FAuth` 数据保留策略符合预期。当前策略建议默认保留本地数据库，避免卸载误删验证码密钥。
- [ ] 直接运行 `src-tauri\target\debug\my2fauth.exe` 时不应弹出额外终端窗口。

## 覆盖率

Windows 推荐使用 `cargo llvm-cov`：

```powershell
cargo install cargo-llvm-cov
cd src-tauri
cargo llvm-cov --html
```

报告默认生成在 `target/llvm-cov/html/index.html`。

Linux 环境也可使用 `cargo tarpaulin`：

```bash
cargo install cargo-tarpaulin
cd src-tauri
cargo tarpaulin --out Html
```

覆盖率报告不是 CI 必需项，但每次改动 OTP、加密、导入导出模块时建议生成一次。
