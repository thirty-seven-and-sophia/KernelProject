# KernelProject

山东大学「果酱蘸生姜队」的 RISC-V 64 小型操作系统内核。当前版本为 **v0.3.0**，基于 KernelProject v0.2.0（`61a9c7d`）和 rCore-Tutorial-v3 第六章，使用 Rust 在 QEMU `virt` 单核环境运行。

内核支持用户态 Shell、系统调用、用户地址空间隔离、定时器抢占、fork/exec/wait、PID 回收及 easy-fs 文件系统。本版本提供 RR 和三级 MLFQ，默认选择 RR。

## 工程结构

| 路径 | 职责 |
| --- | --- |
| `os/src/scheduler/` | 调度策略接口、RR 和三级 MLFQ |
| `os/src/task/` | 进程控制块、PID、状态转换、就绪队列适配和上下文切换 |
| `os/src/trap/`、`os/src/timer.rs`、`os/src/syscall/` | 陷入、时钟、系统调用与调度入口 |
| `os/src/mm/`、`os/src/fs/`、`os/src/drivers/` | SV39 内存管理、文件访问、VirtIO 块设备 |
| `user/` | 用户库、initproc、Shell 和用户态测试程序 |
| `easy-fs/`、`easy-fs-fuse/` | 文件系统库、宿主机镜像生成器 |
| `os/tests/`、`os/scripts/` | 宿主机策略测试和 QEMU 测试入口 |
| `docs/` | [调度架构](docs/scheduler.md)、[MLFQ 设计与验证](docs/mlfq.md)、[代码来源及许可](docs/source-attribution.md) |

## 编译与运行

在 WSL2/Linux 中准备 Rustup、GNU Make、QEMU RISC-V 和 Python 3.8+。根目录的 `rust-toolchain.toml` 固定 Rust 1.100.1 与 `riscv64gc-unknown-none-elf`。下列命令从仓库根目录运行。

```bash
make -C os run SCHED=rr
make -C os run SCHED=mlfq
```

两条命令各自启动 QEMU。内核会打印 `[kernel] scheduler: rr` 或 `[kernel] scheduler: mlfq`。看到 Shell 的 `>>` 后输入 `baseline_tests`，预期输出 `[baseline] ALL PASSED`，退出码为 0，随后返回 Shell。按 Ctrl+A，再按 X 退出 QEMU。

`SCHED=rr` 使用 Cargo 默认策略。 `SCHED=mlfq` 启用 `mlfq` feature。 `SCHED=mlfq-test` 启用 MLFQ 和仅供验证的采样接口。三个模式的内核产物位于各自的 `os/target/<模式>/` 目录。用户程序和文件系统镜像共用路径，请顺序运行下面的构建与回归。

## WSL2 完整验收

```bash
set -e
test_dir=$(mktemp -d)
rustc --edition 2024 --test os/tests/rr_policy.rs -o "$test_dir/rr-policy"
"$test_dir/rr-policy"
rustc --edition 2024 --test os/tests/mlfq_policy.rs \
  --cfg 'feature="mlfq"' --cfg 'feature="mlfq-test"' -o "$test_dir/mlfq-policy"
"$test_dir/mlfq-policy"

make -C os build SCHED=rr
python3 os/scripts/run-baseline.py --sched rr --log "$test_dir/rr-qemu.log"

make -C os build SCHED=mlfq
python3 os/scripts/run-baseline.py --sched mlfq --log "$test_dir/mlfq-qemu.log"

make -C os build SCHED=mlfq-test
python3 os/scripts/run-baseline.py --sched mlfq-test --program mlfq_tests \
  --log "$test_dir/mlfq-test-qemu.log"
printf '测试日志目录 %s\n' "$test_dir"
```

MLFQ 使用 100 Hz 时钟的整 tick 记账。任务主动让权后保留剩余整 tick 配额，各 tick 之间的短时运行可能漏记。在高优先级任务持续就绪时，低优先级任务可能长期等待。终端输入与 `waitpid` 当前使用轮询让权。

内核及本阶段代码采用仓库 [GPL-3.0](LICENSE) 许可，第三方组件遵循各自许可。本文及本队新增的设计文字采用 [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/)。
