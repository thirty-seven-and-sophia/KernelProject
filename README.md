# KernelProject

山东大学「果酱蘸生姜队」的 RISC-V 64 小型操作系统内核。工程基于 rCore-Tutorial-v3 第六章，使用 Rust 交叉编译，在 QEMU `virt` 单核环境运行。v0.2.0 将原有 RR 就绪队列提取为独立调度策略，以 v0.1.0 作为回归基准。

## 工程结构

| 路径 | 职责 |
| --- | --- |
| `os/src/scheduler/` | 就绪任务的调度策略接口和 RR 队列 |
| `os/src/task/` | 进程控制块、PID、状态转换、就绪队列适配和上下文切换 |
| `os/src/trap/`、`os/src/timer.rs`、`os/src/syscall/` | 陷入、时钟、系统调用与调度入口 |
| `os/src/mm/`、`os/src/fs/`、`os/src/drivers/` | SV39 内存管理、文件访问、VirtIO 块设备 |
| `user/` | 用户库、initproc、Shell 和用户态测试程序 |
| `easy-fs/`、`easy-fs-fuse/` | 文件系统库、宿主机镜像生成器 |
| `os/tests/`、`os/scripts/` | RR 宿主机回归测试和 QEMU 测试入口 |
| `docs/` | [调度设计与验证记录](docs/scheduler.md)、[代码来源及许可](docs/source-attribution.md) |

## 编译与运行

在 WSL2/Linux 中准备 Rustup、GNU Make、QEMU RISC-V 和 Python 3.8+。根目录的 `rust-toolchain.toml` 固定 Rust 1.100.1 与 `riscv64gc-unknown-none-elf`。下列命令从仓库根目录运行。

```bash
make -C os run
```

看到 Shell 的 `>>` 后输入 `baseline_tests`。预期输出 `[baseline] ALL PASSED`，退出码为 `0`，随后返回 Shell。按 Ctrl+A，再按 X 退出 QEMU。

自动化验证会先构建内核和应用镜像，再通过 QEMU 串口执行同一个 Shell 命令。

```bash
make -C os build
python3 os/scripts/run-baseline.py --log /tmp/kernelproject-baseline.log

rustc --edition 2024 --test os/tests/rr_policy.rs -o /tmp/kernelproject-rr-tests
/tmp/kernelproject-rr-tests
```

内核及本阶段代码采用仓库 [GPL-3.0](LICENSE) 许可，第三方组件遵循各自许可。本文及本队新增的设计文字采用 [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/)。
