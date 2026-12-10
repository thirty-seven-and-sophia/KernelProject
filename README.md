# KernelProject

山东大学「果酱蘸生姜队」的 RISC-V 64 小型操作系统内核。当前版本为 **v0.6.0**，基于提供的 KernelProject v0.5.0 和 rCore-Tutorial-v3 第六章，使用 Rust 在 QEMU `virt` 单核环境运行。

内核支持用户态 Shell、系统调用、用户地址空间隔离、定时器抢占、fork/exec/wait、PID 回收及 easy-fs 文件系统。调度选项为 RR、整 tick MLFQ、累计用时 MLFQ 和累计用时 MLFQ 加 Aging，默认选择 RR。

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
| `os/src/trace/` | 四种策略共用的内存追踪、捕获控制和串口导出 |
| `docs/` | [调度架构](docs/scheduler.md)、[MLFQ 设计与验证](docs/mlfq.md)、[累计用时实验](docs/accounting.md)、[代码来源及许可](docs/source-attribution.md) |

## 编译与运行

在 WSL2/Linux 中准备 Rustup、GNU Make、QEMU RISC-V 和 Python 3.8+。根目录的 `rust-toolchain.toml` 固定 Rust 1.100.1 与 `riscv64gc-unknown-none-elf`。下列命令从仓库根目录运行。

```bash
make -C os run SCHED=rr
make -C os run SCHED=mlfq
make -C os run SCHED=mlfq-runtime
make -C os run SCHED=mlfq-aging AGING_MS=200
```

各命令分别启动 QEMU 并打印当前策略。看到 Shell 的 `>>` 后输入 `baseline_tests`，预期输出 `[baseline] ALL PASSED`，退出码为 0，随后返回 Shell。按 Ctrl+A，再按 X 退出 QEMU。

`SCHED=rr` 使用 Cargo 默认策略。`SCHED=mlfq` 使用 v0.3.0 的整 tick 配额。`SCHED=mlfq-runtime` 用 RISC-V 时间计数器扣减实际派发区间。各模式的内核产物位于各自的 `os/target/<模式>/` 目录。用户程序和文件系统镜像共用路径，请顺序构建和测试。

## WSL2 完整验收

```bash
logs=$(mktemp -d)
bash os/scripts/test-all.sh "$logs"
bash os/scripts/test-trace.sh "$logs/trace"
```

第一个脚本执行原有宿主测试与 QEMU 回归。第二个脚本运行四策略的追踪专项、默认阈值 Aging 提升追踪、主机分析器测试和 RR 开关对照。事件格式、统计口径和单独运行方法见 [调度事件追踪](docs/trace.md)。以下保留原回归的手动命令。

```bash
set -e
test_dir=$(mktemp -d)
rustc --edition 2024 --test os/tests/rr_policy.rs -o "$test_dir/rr-policy"
"$test_dir/rr-policy"
rustc --edition 2024 --test os/tests/mlfq_policy.rs \
  --cfg 'feature="mlfq"' --cfg 'feature="mlfq-test"' -o "$test_dir/mlfq-policy"
"$test_dir/mlfq-policy"
rustc --edition 2024 --test os/tests/runtime_policy.rs \
  --cfg 'feature="mlfq"' --cfg 'feature="mlfq-runtime"' -o "$test_dir/runtime-policy"
"$test_dir/runtime-policy"

for mode in rr mlfq mlfq-runtime; do
  make -C os build SCHED="$mode"
  python3 os/scripts/run-baseline.py --sched "$mode" --log "$test_dir/$mode-qemu.log"
done

make -C os build SCHED=mlfq-test
python3 os/scripts/run-baseline.py --sched mlfq-test --program mlfq_tests \
  --log "$test_dir/mlfq-test-qemu.log"

for mode in mlfq-accounting-test mlfq-runtime-test; do
  make -C os build SCHED="$mode"
  for run in 1 2 3; do
    python3 os/scripts/run-baseline.py --sched "$mode" --program accounting_tests \
      --log "$test_dir/$mode-qemu-$run.log"
  done
done
printf '测试日志目录 %s\n' "$test_dir"
```

对照实验使用相同的计算负载与 QEMU 指令计时参数。测量口径、预期与观测结果见[累计用时实验](docs/accounting.md)。

内核及本阶段代码采用仓库 [GPL-3.0](LICENSE) 许可，第三方组件遵循各自许可。本文及本队新增的设计文字采用 [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/)。
