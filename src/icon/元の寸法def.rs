//! SVG の元の寸法。SVG を読んで得た幅と高さであり、アイコンの本文だけで決まり、書体や表示倍率では変わらない。
//! 描くとき(`render.rs` の面の寸法)と、描かずに大きさを見積もるとき(`calc収めた論理の大きさ`)が、同じ寸法の式を通す。

use resvg::usvg;

use crate::icon::render;
use crate::measure::{縦横の論理画素, 論理画素};
use crate::texture::画素数の寸法;

/// 描き出せる長辺の画素の個数の上限。誤った大きさの指定で巨大な面を確保しないための歯止めである。
const 長辺の上限: u32 = 4096;

/// SVG の元の寸法とは、SVG を読んで得た、拡大縮小する前の幅と高さの組のことである。
#[derive(Clone, Copy, Debug)]
pub(crate) struct SVGの元の寸法 {
    pub(super) 幅: f64,
    pub(super) 高さ: f64,
}

impl SVGの元の寸法 {
    /// 読んだ SVG の木から作る。
    pub(super) fn from木(木: &usvg::Tree) -> Self {
        Self {
            幅: f64::from(木.size().width()),
            高さ: f64::from(木.size().height()),
        }
    }

    /// 長辺が指定の画素の個数になる大きさで描くときの面の寸法。縦横比は元の寸法のまま保つ。
    pub(super) fn calc描く寸法(self, 長辺: u32) -> 画素数の寸法 {
        let 長辺 = 長辺.clamp(1, 長辺の上限);
        let 倍率 = f64::from(長辺) / self.幅.max(self.高さ);
        画素数の寸法::生成する(
            render::画素の個数へ丸める(self.幅 * 倍率),
            render::画素の個数へ丸める(self.高さ * 倍率),
        )
    }

    /// 描くと画面に出る大きさを、描かずに計算する。論理の大きさの正方形へ、縦横比を保って収めた大きさである
    /// (テクスチャの画素の寸法を正方形へ収める、egui の画像の式と同じ)。
    pub(crate) fn calc収めた論理の大きさ(
        self,
        大きさ: 論理画素,
        表示倍率: f32,
    ) -> 縦横の論理画素 {
        let 寸法 = self.calc描く寸法(render::calc長辺の画素の個数(大きさ, 表示倍率));
        let 辺 = 大きさ.eguiへ渡す値();
        let (幅, 高さ) = (
            <f32 as egui::emath::Numeric>::from_f64(f64::from(寸法.幅())),
            <f32 as egui::emath::Numeric>::from_f64(f64::from(寸法.高さ())),
        );
        let 倍率 = (辺 / 幅).min(辺 / 高さ);
        縦横の論理画素::生成する(
            論理画素::生成する(幅 * 倍率),
            論理画素::生成する(高さ * 倍率),
        )
    }
}
