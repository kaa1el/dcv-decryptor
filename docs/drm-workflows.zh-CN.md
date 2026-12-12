# DRM 工作流架构说明

**状态：** 设计与实现说明，2026-12-09  
**范围：** 通过 Widevine、PlayReady 官方 SDK/CDM 及组织批准的许可证服务进行授权集成。本文不描述原始内容密钥提取或替代性解密流程。

## 当前实现状态

当前检出的 TypeScript/Bun 分支仅支持 Widevine。PlayReady 尚未实现，命令行也没有 DRM 选择参数。

- `index.ts` 负责 CLI 输入、媒体检查、DRM 处理及输出流程编排。
- `pssh.ts` 调用 `mp4dump` 并选择 Widevine SystemID（`edef8ba9-79d6-4ace-a3c8-27dcd51d21ed`），不会选择 PlayReady 初始化数据。
- `pssh_decoder.ts` 预期输入为 Widevine 特定 payload，其中包含 key ID 记录和以 `{"v"` 开始的 JSON。它不是通用 PSSH 或 PlayReady PRO 解析器。
- `key.ts` 使用工作区中的 `node-widevine` 实现 Widevine 会话及许可证交互。
- `cmd.ts` 当前接受文件、账号、私钥和客户端 ID 参数，没有 DRM 选择参数。

当前解析器不能用于 PlayReady 数据。PlayReady PSSH 携带不同的初始化数据，需要使用 PlayReady 专用解析器和 SDK。

### 已知安全缺口

当前 `index.ts` 会在控制台输出许可证标识和会话结果，并将敏感 DRM 相关值写入旁路日志。这与本文后续的日志要求冲突。在受控测试环境以外分发构建产物前，应移除这些输出或进行明确脱敏；不要在问题报告中附上未脱敏日志。

## 共用应用工作流

两条路线应遵循相同的高层应用生命周期，同时将 DRM 专用解析和会话处理封装在各自的适配器内：

1. 接收媒体文件，并验证所选 DRM 路线是否受支持。
2. 检查容器元数据，识别适用的保护系统和初始化数据。
3. 将初始化数据分派给匹配的 DRM 适配器。遇到未知或不匹配的系统时，应给出清晰错误并拒绝继续。
4. 由官方 SDK/CDM 使用已配置的客户端上下文创建并管理会话。
5. 由获批准的许可证服务完成会话授权，并将其签名响应交由 SDK/CDM 处理。
6. 对已授权内容使用厂商支持的播放或离线工作流。受保护的会话材料应留在 SDK/CDM 边界内。
7. 写入运行日志时，不记录凭据、许可证标识、许可证消息或内容密钥。

不能因为容器解析器找到了 PSSH box，就假定请求必然有效。容器元数据发现与许可证授权是两个独立阶段。

## Widevine 路线

### 当前实现

当前实现通过 `mp4dump` 定位 Widevine 初始化数据，再交给 Widevine 专用解码器和 `node-widevine` 会话实现。用户与账号输入、应用流程编排位于 `index.ts`；DRM 专用请求代码位于 `key.ts`。

当前 Widevine 解码器针对已观察到的 payload 格式编写。应将它保留在 Widevine 适配器内，不要把 PlayReady 专用条件混进该解码器。

### 支持的集成边界

在获批准的生产集成中，Widevine 适配器应当：

- 只接受 Widevine 初始化数据。
- 使用获批准的 Widevine SDK/CDM 和已配置的客户端上下文。
- 将会话与许可证消息处理委托给该 SDK/CDM。
- 向应用返回授权/会话结果，而不是原始内容密钥。
- 根据产品需求选择厂商支持的流式或离线模式。这些模式不能互换，应用不得静默切换。

## PlayReady 路线

### 目标工作流

PlayReady 支持应作为一条新路线实现，而不是现有 Widevine 解码器的一种模式：

1. 在媒体元数据中识别 PlayReady SystemID（`9a04f079-9840-4286-ab92-e65be0885f95`）。
2. 使用 PlayReady 专用解析器或获批准的 SDK 解析初始化数据。PlayReady PRO 记录和 WRMHEADER XML 不等同于 `pssh_decoder.ts` 所期望的 Widevine JSON payload。
3. 将解析后的初始化数据交给获批准的 PlayReady SDK/CDM。
4. 由该 SDK/CDM 创建会话，并与组织批准的 PlayReady 许可证服务通信。
5. 在受支持的 SDK/CDM 工作流内处理许可证响应及受保护的播放/离线流程。
6. 只向应用层返回非敏感状态和诊断元数据。

当前分支没有 PlayReady 解析器、SDK 集成、许可证服务配置或 CLI 参数。以上是目标架构，并不表示功能已经可用。

## 两条路线的差异

| 关注点 | Widevine | PlayReady |
| --- | --- | --- |
| 保护系统标识符 | `edef8ba9-79d6-4ace-a3c8-27dcd51d21ed` | `9a04f079-9840-4286-ab92-e65be0885f95` |
| 初始化数据 | Widevine PSSH payload；当前代码预期其特定记录和 JSON | PlayReady PSSH/PRO 与 WRMHEADER 数据；需要 PlayReady 专用解析器 |
| 会话实现 | 当前工作区依赖为 `node-widevine` | 必须使用获批准的 PlayReady SDK/CDM；目前尚未集成 |
| 许可证授权 | Widevine 会话由配置的 Widevine 服务授权 | PlayReady 会话由配置的 PlayReady 服务授权 |
| 当前支持情况 | TypeScript/Bun 分支中有不完整的 Widevine 路线 | 尚未实现 |
| 共用职责 | CLI、文件选择、路线分派、安全诊断 | CLI、文件选择、路线分派、安全诊断 |

共用接口应统一应用层状态和诊断信息，而不是统一 DRM 专用初始化数据或会话内部细节。

## 工作流组件对比

| 工作流阶段 / 组件 | 共用或路线专属 | Widevine | PlayReady | 当前状态 |
| --- | --- | --- | --- | --- |
| CLI 与路线分派 | 共用 | 选择 Widevine 适配器；当前为隐式选择 | 选择 PlayReady 适配器；建议使用 `--drm playready` | 暂无 DRM 选择参数 |
| 容器检查 | 解析器可共用，路线选择专属 | 使用 `mp4dump`，但目前硬编码为选择 Widevine SystemID | 检查器需识别 PlayReady SystemID 并提供其初始化数据 | 检查器已存在，目前只接通 Widevine 选择 |
| 初始化数据解析器 | 路线专属 | 现有 `pssh_decoder.ts` 处理已观察到的 Widevine 特定 payload | 需要 PlayReady 专用解析器或获批准的 SDK 处理 PlayReady PSSH/PRO/WRMHEADER | 有 Widevine 专用解析器；没有 PlayReady 解析器 |
| SDK/CDM 会话 | 路线专属 | 当前工作区使用 `node-widevine` | 为目标平台集成获批准的 PlayReady SDK/CDM | Widevine 路线存在；尚未集成 PlayReady |
| 客户端配置 | 路线专属 | 使用所选 SDK 要求的 Widevine 客户端配置 | 使用 PlayReady SDK 和平台支持的客户端/设备配置 | 必须按 DRM 和环境分别配置 |
| 许可证服务适配器 | 路线专属 | 将 Widevine SDK 流程连接到获批准的 Widevine 许可证服务 | 将 PlayReady SDK 流程连接到获批准的 PlayReady 许可证服务 | 有 Widevine 请求代码；没有 PlayReady 配置 |
| 播放或离线输出 | 应用职责共用，SDK 支持路线专属 | 使用 Widevine SDK 支持的模式和输出路径 | 使用 PlayReady SDK 支持的模式和输出路径 | 由产品要求和平台支持决定模式 |
| 诊断与测试 | 共用 | 脱敏日志、Widevine fixtures、获批准的测试服务 | 脱敏日志、PlayReady fixtures、获批准的测试服务 | 可共用测试框架；PlayReady fixtures/配置待补 |

应用可以共用流程编排和诊断，但每条 DRM 路线都需要自己的初始化数据解析器、SDK/CDM、客户端配置和许可证服务配置。只有路线选择参数，并不代表该 DRM 已获得支持。

## CLI 与适配器设计

建议使用可扩展的单一参数，例如 `--drm <widevine|playready>`，而不是只适用于单一 DRM 的布尔开关。在调用方完成迁移前，可将 `widevine` 保留为兼容性默认值。对于不支持的参数值，以及所选路线与媒体保护元数据不匹配的情况，应明确报错。

未来的适配器边界可以只暴露非敏感操作，例如：

```typescript
export type DrmSystem = "widevine" | "playready";

export interface DrmAdapter {
  readonly system: DrmSystem;
  canHandle(initData: Uint8Array): boolean;
  inspect(initData: Uint8Array): ProtectionMetadata;
  openAuthorizedSession(input: SessionInput): Promise<AuthorizedSession>;
}
```

`AuthorizedSession` 应代表由 SDK/CDM 管理的会话，不应暴露内容密钥，也不应提供应用层的原始密钥导出方法。即使 Widevine 和 PlayReady 适配器实现相同的应用接口，两者的解析器也应保持独立。

## 错误处理与诊断

按阶段报告错误，便于支持人员区分本地解析、授权和 SDK 问题：

- **容器检查：** 缺少 box、box 格式错误或保护系统不受支持。
- **初始化数据解析：** 所选解析器与检测到的 SystemID 不匹配，或输入数据格式错误。
- **SDK/CDM 初始化：** 客户端上下文缺失或无效、安全级别不受支持，或 SDK 初始化失败。
- **许可证授权：** 保留 HTTP 状态码和经过脱敏的服务错误码/消息。`401` 或 `403` 表示服务拒绝了请求，但单凭状态码无法判断具体原因是账号策略、设备策略还是请求兼容性。
- **输出处理：** 报告失败的受支持 SDK 或媒体处理阶段，不要输出受保护的会话材料。

不得记录密码、令牌、`licenseUID`、私钥材料、客户端标识、许可证请求/响应正文或内容密钥。如有请求关联 ID，应与时间戳、DRM 系统和失败阶段一起记录。

## 测试策略

- 使用经过脱敏的非生产 fixture，分别为每种保护系统的元数据解析器编写单元测试。
- 测试 Widevine、PlayReady、不支持的保护系统，以及所选路线与检测到的元数据不匹配的情况。
- 在 SDK 和许可证服务边界使用 mock，覆盖成功、授权拒绝、限流、服务错误和响应格式错误。CI 中不得使用生产凭据。
- 只使用组织批准的测试许可证环境、测试媒体和测试账号运行集成测试。
- 验证日志已脱敏，并确认失败路径不会序列化受保护的会话材料。
- 在配置好 PlayReady SDK/CDM 和获批准的测试许可证环境之前，PlayReady 测试应明确报告路线不可用，而不是模拟成功的许可证流程。

## 实施顺序

1. 确认组织批准的 Widevine 与 PlayReady SDK/CDM 包、支持的运行时目标和测试许可证环境。
2. 定义共用的应用层适配器契约，并将现有 Widevine 路线保留在其适配器后面。
3. 使用经过脱敏的 fixture 添加 PlayReady 元数据检测和解析器测试。
4. 集成获批准的 PlayReady SDK/CDM 和测试服务配置，不将受保护的会话材料暴露给应用层。
5. 添加 `--drm` 选择参数、不匹配处理、脱敏诊断和各路线的集成测试。
6. 仅在两条路线都通过获批准的测试套件后，更新用户帮助和发布说明。
