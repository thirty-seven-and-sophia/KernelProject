# v0.2.0 调度器架构与验证

## 基线与目标

KernelProject v0.1.0（`1d7cc05`）在 `task/manager.rs` 中直接维护 `VecDeque<Arc<TaskControlBlock>>`。新任务和从 CPU 上让出执行权的任务都从队尾进入，`Processor` 从队头取出任务。v0.2.0 提取这项选择策略，并把入队原因显式传给策略，以便后续在同一任务生命周期上比较 RR 和 MLFQ。

## 职责和所有权

| 位置 | 职责 |
| --- | --- |
| `scheduler/mod.rs` | `SchedulingPolicy<T>` 定义 `enqueue(task, reason)` 和 `dequeue()`，`ReadyReason` 表达新建、让权和抢占 |
| `scheduler/round_robin.rs` | 持有就绪条目，始终队尾插入和队头移除。空队列返回 `None` |
| `task/manager.rs` | 在单核 `UPSafeCell` 中持有当前策略，传入 `Arc<TaskControlBlock>` |
| `task/mod.rs`、`task/processor.rs` | 创建任务、转换状态、维护当前任务、切换上下文、处理退出 |

任务进入策略时处于 `Ready`，每次入队转移一个就绪条目的所有权。处理器出队后将任务标记为 `Running`，将条目移入 `Processor.current`。任务层完成 TCB 和处理器的独占访问之后才执行 `__switch`。就绪队列的借用随入队或出队调用返回而释放。空队列仍回到处理器原有的轮询循环。

## 现有调用关系

| 路径 | 调用及状态转换 |
| --- | --- |
| 启动和创建 | `rust_main → add_initproc → add_task`。运行期 `sys_fork → TaskControlBlock::fork → add_task`，子进程在入队前已设为 `Ready` 并配置 fork 返回值，两条路径均传入 `New` |
| 调度和恢复 | `run_tasks → fetch_task → dequeue`，接着由处理器置为 `Running` 并调用 `__switch`。新任务首次运行经 `trap_return` 进入用户态 |
| 主动让权 | `sys_yield → suspend_current_and_run_next`。从处理器取回当前任务，置为 `Ready`，以 `Yielded` 入队，再由 `schedule` 切回处理器的调度循环。终端输入未就绪时也走该路径 |
| 时钟抢占 | `SupervisorTimer → set_next_trigger → preempt_current_and_run_next`。沿用按设备树时钟频率计算的 100 Hz 触发设置，随后以 `Preempted` 执行同样的入队和切换。调度和主动让权各自沿用原有的定时器行为 |
| 执行新程序 | `sys_exec → TaskControlBlock::exec` 在同一进程内替换地址空间与用户陷入上下文 |
| 退出和回收 | `sys_exit` 或用户态异常进入 `exit_current_and_run_next`。普通进程移出处理器，置为 `Zombie`，关闭描述符、回收用户页并将子进程交给 initproc。该进程随后切回调度循环。父进程用 `sys_waitpid` 从子进程列表中移除僵尸进程并回收剩余资源 |

`waitpid` 在子进程仍存活时返回 `-2`，用户库通过反复查询和 `yield` 等待。终端输入未就绪时也会重新进入就绪队列。这些行为属于轮询让权。当前状态集合为 `Ready`、`Running`、`Zombie`。

## 回归记录

在 WSL2 RustOS，使用 Rust 1.100.1（`20ddd0171`）、`riscv64gc-unknown-none-elf`、QEMU 8.2.2、`virt` 与 `-smp 1`，为两个版本分别构建内核、用户程序和 easy-fs 镜像。

| 检查 | v0.1.0 | v0.2.0 |
| --- | --- | --- |
| `make -C os build` | 通过 | 通过 |
| QEMU 启动、用户态 Shell、命令结束后返回提示符 | 通过 | 通过 |
| 原有 `baseline_tests` | `ALL PASSED`，退出码 0 | `ALL PASSED`，退出码 0 |
| RR 策略回归 | 基线版本 | 3 项通过 |

`baseline_tests` 覆盖 fork 隔离、exec、waitpid、PID 复用、文件读写、系统调用入参检查、用户态异常以及无主动让权时的时钟抢占。宿主机测试直接编译内核使用的策略模块，确定性地检查新任务 FIFO、让权和抢占后的队尾重新入队，以及空队列和单任务重新调度。复现命令见 [README](../README.md#编译与运行)。

## 遗留项与后续验证

- 在派发为 `Running` 和离开 CPU 的位置建立累计 CPU 记账。CPU 使用量应跨多次主动让权累加，并明确记账区间是否包含系统调用时间。
- 在可替换的策略实现中加入经典 MLFQ 与防饥饿机制。保留 RR 对照组，使用频繁 `yield`、持续计算和交互任务验证累计配额、服务顺序与等待上限。
- 在任务状态变化和调度入口记录时间戳、PID 与事件原因，以有界内存缓冲积累数据。在引入真实阻塞和唤醒之后再记录相应事件。后续实验应区分响应、周转、就绪等待、CPU 时间和切换次数，并单独测量记录与调度开销。

RR、MLFQ、Aging 与 CPU 时间记账均为已有技术。本阶段的增量是策略边界、入队原因和可复验的 RR 基准。来源见 [代码来源及许可](source-attribution.md)。

本文由果酱蘸生姜队项目按 [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/) 发布。
