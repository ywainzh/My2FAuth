# Typography primitives

- `UiHeading`: 页面标题、分组标题、对话框标题。
- `UiText`: 正文、说明、标签、眉注。
- `UiMono`: 验证码、编号、计数、代码片段。

规则：
- 默认使用系统无衬线字体。
- 只有需要对齐数字、验证码或 ID 时才使用等宽字体。
- 不要在页面组件里直接写新的 `font-family`，优先复用这里的原子组件和全局 token。
