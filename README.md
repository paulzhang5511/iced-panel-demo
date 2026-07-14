# iced-panel-demo

基于 [iced 0.14](https://docs.rs/iced/0.14) 的 `pane_grid` 控件学习 Demo。

## 功能

| 功能 | API | 说明 |
|------|-----|------|
| 分割面板 | `State::split(axis, pane, data)` | 水平/垂直分割一个面板为两个 |
| 关闭面板 | `State::close(pane)` | 关闭面板，返回兄弟面板 |
| 拖拽重排 | `State::drop(pane, target)` | 拖拽面板到目标位置 |
| 调整大小 | `State::resize(split, ratio)` | 拖拽分割线调整面板比例 |
| 焦点追踪 | `State::adjacent(pane, direction)` | 点击或键盘切换焦点 |
| 固定面板 | `PaneData.is_pinned` | 固定面板不可关闭/拖拽 |
| 最大化 | `State::maximize(pane)` / `restore()` | 最大化/恢复面板 |

## 面板类型

3 种面板类型，各自自持 state + Message + update + view：

| 面板 | 功能 | 消息 |
|------|------|------|
| Counter | 计数器 +/-/重置 | `CounterMsg` |
| Text | 文本输入与显示 | `TextMsg` |
| Color | RGB 颜色调节 + 随机 | `ColorMsg` |

## 快捷键

| 快捷键 | 功能 |
|--------|------|
| `Cmd+V` | 垂直分割当前面板 |
| `Cmd+H` | 水平分割当前面板 |
| `Cmd+W` | 关闭当前面板 |
| `Cmd+方向键` | 切换焦点到相邻面板 |

## 架构

```
src/
├── main.rs           # 入口
├── app.rs            # 应用状态 + update/subscription
├── message.rs        # 两层消息定义 (Message + PaneMessage)
├── style.rs          # 通用样式
├── view.rs           # 网格通用视图 (标题栏/布局)
└── pane/             # 面板模块
    ├── mod.rs        #   Pane enum + PaneData<T> + dispatch_on! 宏
    ├── counter.rs    #   CounterPane: state + update + view
    ├── text_editor.rs#   TextPane: state + update + view
    └── color.rs      #   ColorPane: state + update + view
```

### 核心设计

**两层消息派发**：应用级消息处理 grid 操作，`PaneAction { pane, action }` 精确派发到目标面板。

**PaneData\<T\> 包装**：通用属性 (`is_pinned`) 与业务状态分离，通过 `Deref`/`DerefMut` 透传业务方法。

**类型化 PaneMessage**：`PaneMessage::Counter(CounterMsg)` 包装各面板专属消息，`From` 自动转换，消除 `_ => {}` 忽略。

**dispatch_on! 宏**：统一处理 `is_pinned`/`set_pinned` 等通用属性的 match 臂，新增面板类型只需在宏定义加一行。

### 新增面板类型

1. 创建 `pane/new_type.rs` — 写 struct + 专属 Msg + `update()` + `view()`
2. `pane/mod.rs` — 加 `mod` 声明 + enum 变体 + 宏加一行
3. `message.rs` — 加 `PaneMessage::NewType(NewMsg)` + `From` 实现

## 运行

```bash
cargo run
```
