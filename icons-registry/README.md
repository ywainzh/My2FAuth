# My2FAuth 远端图标库（免发版热更新）

当需要为所有已安装的 My2FAuth 客户端新增账户头像时，无需重新构建或发布 exe：

1. 将新的图标文件（推荐 `.svg` 或 `.png`）放入 `icons-registry/icons/` 目录。
2. 在 `icons-registry/manifest.json` 的 `icons` 数组中添加一条记录：

```json
{
  "version": 1,
  "icons": [
    {
      "id": "example-service",
      "name": "Example Service",
      "aliases": ["example", "example.com"],
      "file": "icons/example-service.svg",
      "color": "#2563eb",
      "background": "#eff6ff"
    }
  ]
}
```

3. 提交并推送到 GitHub `main` 分支后，用户在客户端「设置 → 账户图标库 → 同步远端图标库」即可一键增量拉取并保存到本地 SQLite。
