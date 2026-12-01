# evidence 382 · 相机预览帧率（H60，2026-11-30）

设备 RMX3357 / MT6893 / Mali-G77 MC9 / Android 13 / 4 KiB 页。
包 `com.linuxhub.myth.husk`，debug，`husk-bridges` 新产物
`3c9c210215e308babe4fcd2d9df21b3a492eec92fd9bd8d86ab32feb250aa32f` / 649576 B。

## 1 改动（`app-rs/src/camera.rs`）

| 项 | 改前 | 改后 |
|---|---|---|
| 预览尺寸 | 客人要多少给多少，实测 `1920x1080`，一帧 3.1 MB | 上限 `1280x720`，一帧 1.4 MB，`HUSK_CAMERA_MAX_PIXELS` 可覆盖 |
| AE 帧率 | 请求里没有这一项，弱光曝光拉长、sensor 自己掉帧 | `ACAMERA_CONTROL_AE_TARGET_FPS_RANGE` 选 `[30,30]`，取不到再用 `[n,30]` |
| ImageReader 缓冲 | 3 | 6 |
| 取帧 | `AImageReader_acquireNextImage`，按队列顺序回放 | `AImageReader_acquireLatestImage`，只发最新帧；`HUSK_CAMERA_BUFFERED_FRAMES=1` 可退回旧行为 |
| NV12 转换 | UV 逐字节重建 | U/V 交错且行距等于宽时整块 `memcpy`，退回逐字节 |

## 2 Camera2 → NV12（helper 自测，FACT）

```
camera|reader|geometry|before=1280x720/35|set_rc=0|after=1280x720/35
camera|session|request_entries|control_mode_rc=0|ae_mode_rc=0|flash_mode_rc=0|torch=false
camera|session|fps_range|lo=30|hi=30|rc=0
camera|session|open|id=0|1280x720|mode=repeating|repeat_rc=0|sequence=0
camera|frame|fps|seq=30|fps=27.99|span_ms=1035.9|latest_only=true
camera|frame|fps|seq=60|fps=28.94|span_ms=2038.5|latest_only=true
camera|selftest|DONE|frames=60|fps=28.94|span_ms=2038.51|elapsed_ms=2319
```

## 3 camera.sock 全链（guest 侧 `files/camera-client`，FACT）

```
camera-client|OPEN|OK w=1280 h=720 fourcc=NV12 bytes=1382400 id=0
camera-client|PASS|frames=30|elapsed_ms=1385|bye=BYE|seqs=1..30
frames=30 span_ms=1002.6 fps=28.93
```

30 帧的 Camera2 时间戳跨度 1002.6 ms，即一拍 33.4 ms。

## 4 桌面

同一次安装后从应用进桌面，GNOME 桌面完整、顶栏与 Dock 正常，应用首页「硬件接口 ·
相机 / 麦克风」均为「正在工作」。

## 5 未验证

- Snapshot 窗口里的实际观感，需要人眼判断。
- 高通端 Adreno 825 同改动复测。
- 长时间取景的发热与掉帧曲线。
