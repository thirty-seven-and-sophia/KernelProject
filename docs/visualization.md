# 调度实验图表

`python os/scripts/plot-benchmarks.py artifacts/benchmarks` 从经校验的 `processed/` CSV 和 JSON 读取实际样本。Matplotlib 使用无界面 Agg 后端，依赖以 `python -m pip install -r os/scripts/requirements-benchmarks.txt` 安装。程序将每组图输出为 PNG 和 SVG，分别适用于直接查看和文档排版。颜色在全部图中固定，RR 为蓝、基础 MLFQ 为橙、Runtime MLFQ 为青绿、Aging MLFQ 为紫。

| 图表 | 用途 |
| --- | --- |
| `scheduling-gantt` | 分策略显示第一个通过完整性验证的 `mixed` 样本，矩形为真实记录的任务 CPU 区间 |
| `priority-timeline` | 同一组有效样本中任务的优先级阶梯和升降级事件 |
| `first-response`、`turnaround` | 混合负载的首次响应、周转，两图都按启动内的任务中位数比较 |
| `maximum-ready-wait` | 各启动中最长的一次连续就绪等待 |
| `cpu-and-fairness` | 等工作量下 CPU 时间及固定 15 ms 窗口的 Jain 指数 |
| `starvation-pressure` | Q0 压力期间后台等待、用时、进度与前台响应 |
| `trace-overhead` | 三种追踪模式的窗口时长与抢占次数配对差值。派发顺序比较在 `paired-contrasts.csv` 中 |

折线及区间图以测量起点为零点，时间轴单位为 QEMU 虚拟毫秒。甘特图的灰色区段表示未记录的系统活动，Shell、测试协调进程和内核活动都可能位于这些区段。这些区段的 CPU 空闲时间未知。甘特图与优先级时间线只生成完整且通过校验的追踪，禁用模式或溢出捕获缺少足够数据时保留空位。优先级变化表示任务生命周期内的队列级别。

对比图每个点是一轮 QEMU 启动，追踪开销图每个点是一对独立启动的差值。箱线图的箱体覆盖 p25 到 p75，中线是中位数，须延伸到距箱体边界 1.5 倍四分位距内的最远样本。所有实测点保留。无可算样本时标明缺失。图中标记场景和每组样本数，完整工作量和机器配置可在同批 `plan.json` 及单轮 `run.json` 查到。

通过 `python os/tests/benchmark_figures.py artifacts/benchmarks` 验证全矩阵的八组 PNG/SVG、图形结构和甘特图未观测区间标记。图表的原始日志、处理数据、统计报告随实验压缩包一同交付。

本队新增设计文档采用 CC BY-SA 4.0。
