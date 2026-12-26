//! SAM 2.1 推理管线的纯数学层（平台无关）。
//!
//! 承载与设备无关的三段纯逻辑，桌面端可直接 `cargo test`：
//! - [`PromptConsts`]：`prompt_encode_const.bin`（768 个小端 float32，
//!   依次为 posmat[2,128] / point_embed[256] / not_a_point[256]）的解析；
//! - [`encode_point`]：单正向点击 → sparse_prompt[1,2,256] 的
//!   sin/cos 位置编码（与上游 `Sam2PromptEncoder` 误差 < 1e-6）；
//! - [`normalize_rgb888_to_nchw`]：RGB888 → ImageNet 归一化 NCHW float32；
//! - [`select_and_threshold`]：多模态候选掩码按 IoU 择优并阈值化（>0）。
//!
//! 本模块不依赖 Android / JNI；张量绑定与推理在 `litert_jni::sam_session`。

/// ImageNet 归一化均值（RGB 顺序）。
pub const IMAGENET_MEAN: [f32; 3] = [0.485, 0.456, 0.406];

/// ImageNet 归一化标准差（RGB 顺序）。
pub const IMAGENET_STD: [f32; 3] = [0.229, 0.224, 0.225];

/// 模型输入空间边长（点提示坐标所在空间，1024×1024）。
pub const MODEL_SPACE: f32 = 1024.0;

/// sparse_prompt 单个 token 的维度（也是常量文件里三段各自的元素数）。
pub const TOKEN_DIM: usize = 256;

/// 点提示编码常量文件的总 float 数（posmat 2×128 + point_embed 256 + not_a_point 256）。
pub const CONST_FLOAT_COUNT: usize = TOKEN_DIM * 3;

/// 点提示编码常量（自 `prompt_encode_const.bin` 解析）。
#[derive(Debug, Clone)]
pub struct PromptConsts {
    /// 位置编码矩阵 [2,128]（行主序：第 0 行对应 x，第 1 行对应 y）。
    pub posmat: Vec<f32>,
    /// 正向点位置嵌入 [256]。
    pub point_embed: Vec<f32>,
    /// 填充点常量 [256]。
    pub not_a_point: Vec<f32>,
}

impl PromptConsts {
    /// 从小端字节流解析常量；长度不符返回 `None`。
    pub fn from_le_bytes(bytes: &[u8]) -> Option<Self> {
        if bytes.len() != CONST_FLOAT_COUNT * 4 {
            return None;
        }
        let mut floats = Vec::with_capacity(CONST_FLOAT_COUNT);
        for chunk in bytes.chunks_exact(4) {
            floats.push(f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]));
        }
        Some(Self {
            posmat: floats[0..TOKEN_DIM].to_vec(),
            point_embed: floats[TOKEN_DIM..TOKEN_DIM * 2].to_vec(),
            not_a_point: floats[TOKEN_DIM * 2..CONST_FLOAT_COUNT].to_vec(),
        })
    }
}

/// 把单正向点击 `(x, y)`（1024 模型空间）编码为 sparse_prompt `[1,2,256]`。
///
/// `out` 长度必须为 512（token0 = sin/cos 位置编码 + point_embed，
/// token1 = not_a_point）；长度不符时静默返回（调用方按 JNI 错误路径处理）。
pub fn encode_point(x: f32, y: f32, consts: &PromptConsts, out: &mut [f32]) {
    if out.len() != TOKEN_DIM * 2 {
        return;
    }
    // 半像素偏移 + 归一化到 [-1, 1]，与上游 _get_1d_sine_embed 对齐。
    let cx = 2.0 * ((x + 0.5) / MODEL_SPACE) - 1.0;
    let cy = 2.0 * ((y + 0.5) / MODEL_SPACE) - 1.0;
    for i in 0..(TOKEN_DIM / 2) {
        let coord = 2.0 * core::f32::consts::PI
            * (cx * consts.posmat[i] + cy * consts.posmat[TOKEN_DIM / 2 + i]);
        out[i] = coord.sin();
        out[TOKEN_DIM / 2 + i] = coord.cos();
    }
    // token0：位置编码叠加正向点嵌入。
    for i in 0..TOKEN_DIM {
        out[i] += consts.point_embed[i];
    }
    // token1：填充点常量原样拷贝。
    out[TOKEN_DIM..TOKEN_DIM * 2].copy_from_slice(&consts.not_a_point);
}

/// RGB888（HWC 行主序）→ ImageNet 归一化 NCHW float32。
///
/// `w * h * 3` 必须同时等于 `rgb` 与 `out` 的长度；长度不符时静默返回。
pub fn normalize_rgb888_to_nchw(rgb: &[u8], w: usize, h: usize, out: &mut [f32]) {
    let plane = w * h;
    if rgb.len() != plane * 3 || out.len() != plane * 3 {
        return;
    }
    for c in 0..3 {
        let mean = IMAGENET_MEAN[c];
        let std = IMAGENET_STD[c];
        for i in 0..plane {
            out[c * plane + i] = (rgb[i * 3 + c] as f32 / 255.0 - mean) / std;
        }
    }
}

/// IoU 分数（候选数 = [`MASK_CANDIDATES`]）argmax，返回最优候选下标。
pub fn argmax_iou(scores: &[f32]) -> usize {
    debug_assert_eq!(scores.len(), MASK_CANDIDATES);
    let mut best = 0;
    for i in 1..MASK_CANDIDATES {
        if scores[i] > scores[best] {
            best = i;
        }
    }
    best
}

/// 多模态候选掩码数（SAM 2.1 解码器固定输出 3 个候选）。
pub const MASK_CANDIDATES: usize = 3;

/// 从候选掩码 logits 中按 IoU 择优并阈值化（>0）为二值掩码。
///
/// `masks` 为 `[3, plane]` 行主序，`plane == out.len()`；
/// `iou` 长度必须为 [`MASK_CANDIDATES`]。输出元素只有 0.0 / 1.0。
pub fn select_and_threshold(masks: &[f32], iou: &[f32], out: &mut [f32]) {
    let plane = out.len();
    if masks.len() != plane * MASK_CANDIDATES || iou.len() != MASK_CANDIDATES {
        return;
    }
    let best = argmax_iou(iou);
    for i in 0..plane {
        out[i] = if masks[best * plane + i] > 0.0 { 1.0 } else { 0.0 };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 仓库内真实常量文件（构建期嵌入，保证测试自包含）。
    const CONST_BYTES: &[u8] =
        include_bytes!("../../app/src/main/assets/sam/prompt_encode_const.bin");

    /// 与上游实现对齐时使用的参考值容差（README 记录误差 ~3.7e-7）。
    const F32_TOL: f32 = 1e-6;

    fn load_consts() -> PromptConsts {
        PromptConsts::from_le_bytes(CONST_BYTES).expect("const file parses")
    }

    #[test]
    fn const_file_parses_with_expected_values() {
        let c = load_consts();
        assert_eq!(c.posmat.len(), TOKEN_DIM);
        assert_eq!(c.point_embed.len(), TOKEN_DIM);
        assert_eq!(c.not_a_point.len(), TOKEN_DIM);
        // 抽样核对解析布局（参考值由 numpy 从同一文件读出）。
        assert!((c.posmat[0] - (-0.034_726_612)).abs() < F32_TOL);
        assert!((c.posmat[1] - 0.110_628_716).abs() < F32_TOL);
        assert!((c.posmat[TOKEN_DIM - 1] - (-1.553_933_0)).abs() < 1e-4);
        assert!((c.point_embed[0] - (-0.007_569_219)).abs() < F32_TOL);
        assert!((c.not_a_point[0] - 0.013_688_902).abs() < F32_TOL);
    }

    #[test]
    fn const_file_rejects_wrong_length() {
        assert!(PromptConsts::from_le_bytes(&CONST_BYTES[..100]).is_none());
        assert!(PromptConsts::from_le_bytes(&[]).is_none());
    }

    #[test]
    fn encode_point_matches_upstream_reference() {
        let c = load_consts();
        let mut out = vec![0.0f32; TOKEN_DIM * 2];
        encode_point(512.0, 384.0, &c, &mut out);
        // 参考值：numpy 按上游公式（c @ posmat → sin/cos → +point_embed）计算。
        let expect = [
            -0.667_443_2,  // 0
            1.002_689_2,   // 1
            0.800_376_9,   // 64
            0.642_968_5,   // 127
            -0.762_494,    // 128
            -0.749_086_2,  // 200
            -0.765_967_4,  // 255
            0.013_688_902, // 256（not_a_point[0]）
            0.003_240_257, // 511
        ];
        let idx = [0, 1, 64, 127, 128, 200, 255, 256, 511];
        for (&i, &e) in idx.iter().zip(expect.iter()) {
            assert!(
                (out[i] - e).abs() < F32_TOL,
                "index {i}: got {}, want {e}",
                out[i]
            );
        }
        // 换一个非对称点再验一组，避免单点巧合。
        encode_point(100.0, 900.0, &c, &mut out);
        let expect2 = [
            0.947_021,   // 0
            0.404_250_9, // 1
            0.436_491_6, // 64
            -0.967_595_2, // 127
            0.286_804_35, // 128
            0.260_078_5,  // 200
            0.243_749_6,  // 255
        ];
        let idx2 = [0, 1, 64, 127, 128, 200, 255];
        for (&i, &e) in idx2.iter().zip(expect2.iter()) {
            assert!((out[i] - e).abs() < F32_TOL, "index {i}: got {}", out[i]);
        }
    }

    #[test]
    fn encode_point_ignores_wrong_out_length() {
        let c = load_consts();
        let mut out = vec![0.0f32; 16];
        encode_point(1.0, 2.0, &c, &mut out);
        // 未写入任何内容。
        assert!(out.iter().all(|&v| v == 0.0));
    }

    #[test]
    fn normalize_maps_hwc_to_nchw_with_imagenet_stats() {
        // 2×2 图像：像素 0 = (0, 255, 128)，其余为 0。
        let rgb: Vec<u8> = vec![
            0, 255, 128, 0, 0, 0, //
            0, 0, 0, 0, 0, 0,
        ];
        let mut out = vec![0.0f32; 12];
        normalize_rgb888_to_nchw(&rgb, 2, 2, &mut out);
        // NCHW：C0 平面前 4 个元素 = 左上像素 R 通道。
        assert!((out[0] - (0.0f32 / 255.0 - 0.485) / 0.229).abs() < F32_TOL);
        // C1 平面 = G 通道。
        assert!((out[4] - (255.0f32 / 255.0 - 0.456) / 0.224).abs() < F32_TOL);
        // C2 平面 = B 通道。
        assert!((out[8] - (128.0f32 / 255.0 - 0.406) / 0.225).abs() < F32_TOL);
        // 右下像素（索引 3）全零 → 归一化后为负均值/标准差。
        assert!((out[3] - (-0.485f32 / 0.229)).abs() < F32_TOL);
        assert!((out[11] - (-0.406f32 / 0.225)).abs() < F32_TOL);
    }

    #[test]
    fn select_and_threshold_picks_best_iou_candidate() {
        let plane = 4;
        // 候选 0：前半为正；候选 1：全正；候选 2：全负。
        let mut masks = vec![0.0f32; plane * MASK_CANDIDATES];
        for i in 0..plane / 2 {
            masks[i] = 5.0;
        }
        for i in plane..plane * 2 {
            masks[i] = 1.0;
        }
        for i in plane * 2..plane * 3 {
            masks[i] = -1.0;
        }
        let iou = [0.9, 0.2, 0.5];
        let mut out = vec![0.0f32; plane];
        select_and_threshold(&masks, &iou, &mut out);
        assert_eq!(out, vec![1.0, 1.0, 0.0, 0.0]);
        // 换最优候选后再验。
        let iou2 = [0.1, 0.2, 0.9];
        select_and_threshold(&masks, &iou2, &mut out);
        assert_eq!(out, vec![0.0, 0.0, 0.0, 0.0]);
    }

    #[test]
    fn argmax_iou_prefers_first_on_tie() {
        assert_eq!(argmax_iou(&[0.5, 0.5, 0.1]), 0);
        assert_eq!(argmax_iou(&[0.1, 0.9, 0.3]), 1);
        assert_eq!(argmax_iou(&[0.1, 0.2, 0.8]), 2);
    }
}
