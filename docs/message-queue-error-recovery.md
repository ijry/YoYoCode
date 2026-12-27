# 错误轮次暂停待发送队列与原会话继续

- 新的会话级 `message_queue_state` 与 `message_queue_attempt` 分开记录发送 attempt 与暂停/恢复控制，不修改已提交队列条目的 submitted 水位。
- manager 的普通/排队发送在命令入队前创建 attempt；emit 边界在 TurnComplete/Error/Disconnected 清空 state 前捕获稳定结果，lifecycle 按 seq 结算，成功或失败与实际 attempt 关联。
- `end_turn` 且无 active terminal AIR failure 才是成功；普通 warning、非终结模式设置错误、用户主动取消不视为任务错误。恢复轮次取消/再次失败仍暂停。
- 暂停只拦**队列**，不拦**对话**：`paused` 下用户直接在输入框发送的普通提示词由 `begin_attempt` 同事务受理（状态转 `open` + active attempt），不再入队等按钮。暂停因此自动解除并广播 `message-queue:state`；该轮失败会以这条用户消息为新 failed attempt 重新暂停，成功则放开队列。`resume_requested`/`resuming` 期间仍走队列，因为会话会拒绝第二个回合。
- manager 有两道重复的门槛：`send_prompt_linked_full` 在写 `InProgress`/发事件**之前**也查一遍 state，`begin_attempt` 在入队前才是原子 CAS。两处必须同步，否则前置检查会先拒掉直发。现在以 `manual_override` 区分来源：composer 直发与用户手点的队列行为 `true`（可越过 paused），自动 drain 的 `send_queued_prompt` 与续跑指令为 `false`（paused 必须拒绝）。新增 `send_manual_queued_prompt` 包装给 `send_item_now` 用。
- queue claim 事务检查会话 open 且无 active attempt；save、重启、重排、delete 和未来定时修改不能解除暂停。
- 用户点击“继续未完成任务”调用 `message_queue_continue {ownerId,failedAttemptId}`，CAS 创建 resume_requested。Rust优先在原会话发继续指令，不重发原任务，不放普通队列尾部；resuming期间保留pause，仅实际success后open。
- 顶部提示在drag list外，queue空也渲染；错误摘要、继续按钮及恢复中disabled，两客户端同语义。提示右上角可手动关闭（按 `failed_attempt_id` 记忆，仅隐藏提示、不改暂停状态；新失败会重新弹出），10 语 i18n `dismissNotice`。
- `paused` 下每条 PENDING 队列行也获得「发送此消息并继续会话」按钮：`send_item_now` 接受 `paused`，按 id claim 指定行（可跳过 FIFO 头选任意一行）→ `begin_attempt` 同事务解除暂停并广播状态；成功才放开队列，失败重新暂停并在该行显示错误。`resume_requested`/`resuming`、claimed/sending 与 failed/uncertain 行不提供（失败行仍走带重复发送确认的 retry）。`send_item_now` 仍拒绝 live attempt 与续跑回合。
- host capability `pause_recovery:true`；新 `message_queue_state` API与`message-queue://state`广播revision防旧响应降级。旧host无该能力不启新入口。
- migration `m20261106_000002_message_queue_pause`；restart未结算attempt变paused，原external_id/cwd续连，无可靠结果时不盲目自动继续。

## 在新会话中继续时的暂停

- 旧会话保留 `manual_pause`，避免两份队列重复派发。用户主动暂停也沿用 `manual_pause`，不会因发送普通消息或 `/compact` 成功而解除。
- 新会话从报错或恢复中的队列继承 `continuation_error`，不复制旧轮次 ID。首次续接成功不自动发送旧任务。新会话发生错误后，用户直发消息（含 `/compact`）或选择继续，待该轮成功才解除扣留；压缩期间和失败时都不会抢发已排队的「继续」。
- 选择「达到会话轮次上限时 → 在新会话中继续」后，后续用户轮次若再次达到轮数上限，或收到「当前会话上下文已接近 250K 上限，请直接新开一个会话继续」这类明确要求换会话的报错，可以再次续接。新会话沿用 `continuation_error`，不放行待发送队列。原会话内的自动重试仍受该限制；手动暂停、停止及审批拒绝仍会阻止自动续接。
- 旧版本已经保存为 `manual_pause` 的记录无法区分来源。按保守策略，即使该 HOLD 原本由报错继承而来，成功发送普通消息或 `/compact` 也不会自动解除；需要在目标会话输入框「+ → 队列控制 → 恢复自动发送」明确操作一次。不要同时恢复两份相同队列。

## 验证

SQLite暂停/恢复6例、SessionState结果捕获4例、manager+bus+lifecycle+drainer A失败→B不发→继续→success→B闭环已跑；UI空队列提示/恢复禁按钮已跑；App Jest与Web编译成功，准确数量以实际测试日志为准；全部状态保存/继续均宿主控制。

## 报错自动放行：队首是「继续」指令时不再暂停

- 报错（`failed`，非用户停止、也非恢复轮取消）结算时，`complete_attempt` 解析**队首 pending 行**（与 `claim_next` 同序 sort_order,id；未到时间的定时行按透明规则跳过）的展示文本：命中「继续指令」判定则**不写 paused**，状态保持 `open`（failed_attempt_id/error/hold 全清），drainer 照常把这条队列消息发进原会话 —— 用户自己排队的「继续」就是恢复决定，用的是他的原话而不是宿主的固定话术。
- 「继续指令」判定（`is_continue_instruction`，纯函数）：去首尾空白后非空、**单行**、≤120 字符，且以 10 种 UI 语言的任一继续关键词**开头**（拉丁文不区分大小写）：继续/繼續/接着/接著、continue/resume/carry on/go on、続行/続け/続き、계속/이어서、continúa/continuar/sigue、fortsetzen/weiter、continuez/reprend、continua/retoma、متابعة/تابع/استمر。规则保守可调：开头贴合关键词的超长说明（>120 字符）或多行文本按普通任务处理（不放行）。
- 它出队后再次报错 → 队首已是普通消息 → 队列照旧 paused 等人，收敛。用户停止的 hold、恢复轮取消的 paused、空队列/无队首/草稿损坏 → 全部维持原有暂停行为。
