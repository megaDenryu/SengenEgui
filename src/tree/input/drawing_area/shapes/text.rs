//! 図の文字。図の点に寄せて、欄の論理画素で測った大きさで書く1行の文字である。等高線の高さと粗マスの高さの数字に使う。
//! 最大の幅を付けると、文字の箱がその幅を超える描画では書かない。文字の幅は描く時点の書体でしか測れないためである。
//! 縁取りは、egui の文字が縁の線を持たないため、縁取りの色の同じ文字を周りの8方向へ縁取りの太さの半分だけずらして先に書き、
//! その上に本体を書いて表す。下地の色に関わらず数字を読めるようにするためである。

use super::文字の寄せ;
use crate::measure::論理画素;
use crate::tree::input::drawing_area::coordinate_map::欄の座標の写し;
use crate::tree::input::drawing_area::figure_point::図の点;

/// 図の文字とは、合わせる図の点と、文字列と、欄の論理画素で測った大きさと、色と、寄せと、縁取り（無ければ縁取らない）の組のことである。
pub struct 図の文字 {
    位置: 図の点,
    文字列: String,
    大きさ: 論理画素,
    色: egui::Color32,
    寄せ: 文字の寄せ,
    縁取り: Option<(egui::Color32, 論理画素)>,
    最大の幅: Option<論理画素>,
}

impl 図の文字 {
    /// 図の点に箱の中央を合わせて書く、縁取りの無い文字を作る。
    pub fn 生成する(
        位置: 図の点,
        文字列: impl Into<String>,
        大きさ: 論理画素,
        色: egui::Color32,
    ) -> Self {
        Self {
            位置,
            文字列: 文字列.into(),
            大きさ,
            色,
            寄せ: 文字の寄せ::中央,
            縁取り: None,
            最大の幅: None,
        }
    }

    /// 文字の箱のどこを図の点に合わせるかを指定する。
    pub fn 寄せる(mut self, 寄せ: 文字の寄せ) -> Self {
        self.寄せ = 寄せ;
        self
    }

    /// 縁取りの色と太さ（欄の論理画素）を付ける。
    pub fn 縁取る(mut self, 色: egui::Color32, 太さ: 論理画素) -> Self {
        self.縁取り = Some((色, 太さ));
        self
    }

    /// 文字の箱の幅が渡した幅（欄の論理画素）を超えるときは書かないようにする。粗マスの高さの数字を、粗マスの描く幅に収まるときだけ書くときに使う。
    pub fn 幅に収まるときだけ書く(mut self, 最大の幅: 論理画素) -> Self {
        self.最大の幅 = Some(最大の幅);
        self
    }

    pub(super) fn 描く(&self, 筆: &egui::Painter, 写し: &欄の座標の写し) {
        let 書体 = egui::FontId::proportional(self.大きさ.eguiへ渡す値());
        let 箱 = 筆.layout_no_wrap(self.文字列.clone(), 書体.clone(), self.色);
        if self
            .最大の幅
            .is_some_and(|最大| 箱.size().x > 最大.eguiへ渡す値())
        {
            return;
        }
        let 左上 = self
            .寄せ
            .eguiへ渡す値()
            .anchor_size(写し.図の点を画面の位置へ写す(self.位置), 箱.size())
            .min;
        if let Some((縁の色, 太さ)) = self.縁取り {
            let 縁の箱 = 筆.layout_no_wrap(self.文字列.clone(), 書体, 縁の色);
            let ずらす量 = 太さ.eguiへ渡す値() / 2.0;
            for (横, 縦) in 縁取りの8方向() {
                let ずらした左上 = 左上 + egui::vec2(横, 縦) * ずらす量;
                筆.galley(ずらした左上, 縁の箱.clone(), 縁の色);
            }
        }
        筆.galley(左上, 箱, self.色);
    }
}

// 縁取りを書く8方向。斜めも辺と同じ長さだけずらすため、斜めの成分は2の平方根分の1にする。
fn 縁取りの8方向() -> [(f32, f32); 8] {
    let 斜め = std::f32::consts::FRAC_1_SQRT_2;
    [
        (1.0, 0.0),
        (-1.0, 0.0),
        (0.0, 1.0),
        (0.0, -1.0),
        (斜め, 斜め),
        (斜め, -斜め),
        (-斜め, 斜め),
        (-斜め, -斜め),
    ]
}
