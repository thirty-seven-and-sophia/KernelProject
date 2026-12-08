# 代码来源

本项目基于原有 rCore 第六章参考工程逐步重建。

上游项目：rCore-Tutorial-v3
上游版本：47bbec297476f0009b8b3ac99fc9fb11743bd837

复用文件：
- entry.asm
- linker-qemu.ld
- console.rs
- sbi.rs
- .cargo/config.toml

新增或适配：
- main.rs
- lang_items.rs
- Cargo.toml
- Makefile