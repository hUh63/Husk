# evidence 383 · 视频 CPU 路径的读后释放与 offset 缺陷（2026-11-30）

设备 RMX3357 / MT6893。包 `com.linuxhub.myth.husk`，debug。
`husk-bridges` 新产物 md5 `1cb5d23040368a901c94259ce47a5f14`，已装机。

## 1 改前代码的三处问题（FACT，读码可查）

| 位置 | 问题 |
|---|---|
| `app-rs/src/video/bridge.rs` 原 550–556 行 | `AMediaCodec_getOutputBuffer` 之后立刻 `AMediaCodec_releaseOutputBuffer(codec, i, false)`，再从 `ptr` 读像素。NDK 文档：release 返回后该 buffer 归 codec，内容未定义，MTK 会立即用它写下一帧。读到旧帧、半写帧或已回收区域 |
| 同一段 | 没有加 `AMediaCodecBufferInfo.offset`。`fixed_ring.rs` 写的是 `output_ptr.add(offset)`，这条路直接拿 `ptr`，offset 非 0 时整帧从错误字节开始 |
| 同一段 | I420 拆成 y/u/v 三个 Vec，再逐字节交错成 NV12，1080p 每帧多两遍全帧拷贝 |

对照：`app-rs/src/video/fixed_ring.rs` 一直先拷后 release 且带 offset，正确写法就在同仓库。

## 2 改后（FACT，源码）

- 先 `repack` 拷完再 `releaseOutputBuffer`；所有提前返回的分支都补了 release。
- 读写起始为 `ptr.add(offset)`，`offset >= capacity` 直接报错，不再越界。
- `repack_i420` 直接产出最终 NV12：Y 行拷贝；`COLOR_FormatYUV420SemiPlanar` 的 UV 已是交错，按行整块拷贝；`COLOR_FormatYUV420Planar` 才逐像素交错。少两遍全帧拷贝。
- `take_frame` 在客人等某个 PTS、而队列已满且不含它时，丢队首那张没人要的，避免 High profile 显示序与解码序不同造成的死等。

## 3 装机结果（FACT）

```
video|bridge|API|libmediandk.so
video|bridge|LISTEN|.../rootfs/run/husk/video.sock
```

新 helper 起得来，video.sock 建立，crash buffer 为空。

## 4 未验证

- 1080p / High profile 的实际帧率与画面：本轮没跑出来。设备上 `files/video-bridge` 是被覆盖成 8 字节的残骸，`files/video-cpu` 是 0 字节；headless 起 `gst-launch-1.0 ... vaapih264dec` 时插件扫描子进程拿不到 loader 的路径翻译，`vaapih264dec` 注册不上。旧结论仍以 `367-video-va-ab-20261128` 的 A/B 为准。
- 乱码与条纹是否消失，需要在 totem 里放 1080p High 片源看。
