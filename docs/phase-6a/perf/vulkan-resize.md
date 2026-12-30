**Historical measurements.** See the [corrected live allocation analysis](vulkan-accounting.md) before interpreting these counter values.

# Phase 6A · Vulkan resize isolation

The [resize harness](../../../apps/desktop-rust/pilot/vk-resize.ps1) runs four sizes per cycle in a disposable profile. Each size is held for 400 ms. The blank case renders Iced space without the shell, scene or HUD. Samples are Windows shared GPU bytes for the test process, expressed below in decimal MB. Cycle 0 precedes the first resize. Each pair used the same executable across backends.

| Locked release | Start | Cycle 7 | Cycle 10 |
| --- | ---: | ---: | ---: |
| [Blank DX12](blank12dx/gpu.csv) | 49.5 | 52.5 | 52.5 |
| [Blank Vulkan](blank12locked/gpu.csv) | 86.0 | 479.9 | — |
| [Shell DX12](shell12dx/gpu.csv) | 55.7 | 61.1 | 61.2 |
| [Shell Vulkan](shell12locked/gpu.csv) | 90.0 | 492.6 | — |

The final Vulkan controls were limited to seven cycles to stay below the safety stop. The [shell hash](shell12locked/executable.sha256) matches the [installed pilot](installed11.sha256). Reproduction in a blank application rules out dashboard logic as a necessary cause. It does not distinguish Iced, wgpu, Vulkan presentation and the Intel driver.

## Discarded experiments

- [Initial shell](shell12/gpu.csv) grew by 566.6 MB in ten cycles. [Releasing the previous swapchain before replacement](shell12destroy/gpu.csv) reduced growth to 210.6 MB. The experiment used wgpu-hal 27.0.4 Surface::unconfigure before configuring without an old swapchain.
- [Recreating the surface](shell12window/gpu.csv) in iced_winit 0.14.1 still grew by 217.3 MB. A [60 ms pause](blank12drain/gpu.csv) after dropping the old surface still showed steady growth on the blank window.
- Both [FIFO](w12fifo/gpu.csv) and [immediate](w12immediate/gpu.csv) grew on the surface recreation variant. The device [rejected mailbox](w12mailbox/probe.stderr) as unsupported.

Neither experimental dependency is enabled. The lockfile was restored and both binaries rebuilt offline. Do not ship the experimental changes. Keep DX12 selected. Physical presentation timing, mixed DPI and other hardware remain independent validation requirements.

## Reproduction from apps/desktop-rust

Choose fresh trial names. Run each command separately and retain the 512 MiB safety stop.

~~~powershell
cargo build --release --locked --example heap_sizes --bin jarvis-probe
./pilot/vk-resize.ps1 -Backend dx12 -Trial dxblank
./pilot/vk-resize.ps1 -Backend dx12 -Trial dxshell -Shell
./pilot/vk-resize.ps1 -Backend vulkan -Trial vkblank -Cycles 7
./pilot/vk-resize.ps1 -Backend vulkan -Trial vkshell -Shell -Cycles 7
~~~
