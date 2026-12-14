//! 画像の表示。
//!
//! 前提: 出所が URI（`file://`・`https://`・`bytes://`）のとき、egui 本体は画像の復号器を
//! 持たないため、利用側が起動時に読み込み器を導入していなければ表示できない
//! （egui_extras の `install_image_loaders` 等）。読み込み器なしで確実に表示できる出所は
//! `画像の出所::テクスチャ`（利用側が画素から作って egui に登録済みのテクスチャ。`差し替えられるテクスチャ` から作る）だけである。

use crate::measure::{
    割合で表した矩形, 大きさの見積もり, 縦横の論理画素, 置ける範囲, 論理画素, 長さの上限,
};
use crate::tree::display::image_source::画像の出所;

/// 画像型とは、画像を表示する部品の記述のことである。
pub struct 画像型 {
    出所: 画像の出所,
    最大幅指定: Option<論理画素>,
    表示寸法指定: Option<表示寸法の収め方>,
    描く部分指定: Option<割合で表した矩形>,
    向き: 描く向き,
}

/// 描く向きとは、画像をそのまま描くか、左右を入れ替えて（鏡に映したように）描くかの区別のことである。
#[derive(Clone, Copy)]
enum 描く向き {
    そのまま,
    左右を反転,
}

impl 描く向き {
    /// egui の uv へ向きを写す。左右を反転するときは、uv の左端と右端を入れ替える。egui は uv の範囲を
    /// 描く矩形へ線形に写すため、左端が右端より大きい uv は左右を入れ替えた絵になる。
    fn uvへ写す(self, uv: egui::Rect) -> egui::Rect {
        match self {
            Self::そのまま => uv,
            Self::左右を反転 => egui::Rect::from_min_max(
                egui::pos2(uv.max.x, uv.min.y),
                egui::pos2(uv.min.x, uv.max.y),
            ),
        }
    }
}

/// 表示寸法の収め方とは、指定の幅と高さへ画像をどう合わせて描くかの区別のことである。
#[derive(Clone, Copy)]
enum 表示寸法の収め方 {
    縦横比を保って収める(縦横の論理画素),
    縦横比を保たずに引き伸ばす(縦横の論理画素),
}

impl 表示寸法の収め方 {
    fn egui部品へ反映する(self, 部品: egui::Image<'static>) -> egui::Image<'static> {
        match self {
            Self::縦横比を保って収める(寸法) => {
                部品.fit_to_exact_size(寸法.eguiへ渡す値())
            }
            Self::縦横比を保たずに引き伸ばす(寸法) => 部品
                .fit_to_exact_size(寸法.eguiへ渡す値())
                .maintain_aspect_ratio(false),
        }
    }
}

impl 画像型 {
    pub(crate) fn 新規(出所: 画像の出所) -> Self {
        Self {
            出所,
            最大幅指定: None,
            表示寸法指定: None,
            描く部分指定: None,
            向き: 描く向き::そのまま,
        }
    }

    /// 表示する幅の上限を指定する。縦横比は保つ。
    pub fn 最大幅(mut self, 幅: 論理画素) -> Self {
        self.最大幅指定 = Some(幅);
        self
    }

    /// 表示する幅と高さを指定する。縦横比を保って、指定の幅と高さに収まる最大の大きさで描く。
    /// 指定の縦横比が画像と一致するときは、指定の幅と高さにちょうど描く。
    /// 最大幅も指定したときは、幅は最大幅を超えない。`表示寸法へ引き伸ばす` とは後に書いた方が効く。
    pub fn 表示寸法(mut self, 寸法: 縦横の論理画素) -> Self {
        self.表示寸法指定 = Some(表示寸法の収め方::縦横比を保って収める(
            寸法,
        ));
        self
    }

    /// 縦横比を保たず、指定の幅と高さへちょうど引き伸ばして描く。`表示寸法` とは後に書いた方が効く。
    pub fn 表示寸法へ引き伸ばす(mut self, 寸法: 縦横の論理画素) -> Self {
        self.表示寸法指定 = Some(表示寸法の収め方::縦横比を保たずに引き伸ばす(寸法));
        self
    }

    /// 画像のうち描く部分を、画像の幅と高さに対する割合の矩形で指定する。指定の無い部分は描かない。
    /// 出所がテクスチャなら、縦横比は描く部分の縦横比で保つ。出所が URI のときは画像全体の縦横比で保つ
    /// （読み込むまで画像の大きさが分からないため）。
    pub fn 描く部分(mut self, 部分: 割合で表した矩形) -> Self {
        self.描く部分指定 = Some(部分);
        self
    }

    /// 左右を入れ替えて（鏡に映したように）描く。描く部分を指定したときは、その部分の中で左右を入れ替える。
    /// 描く大きさと押せる範囲は変わらない。
    pub fn 左右を反転する(mut self) -> Self {
        self.向き = 描く向き::左右を反転;
        self
    }

    // 大きさの見積もり。画像の元の大きさが分かるテクスチャだけを見積もり、URI の画像は読み込むまで分からないため見積もれない。
    // 表示寸法を指定していなければ、egui は残りの範囲へ縦横比を保って広げるため、幅と高さの両方に上限がある範囲でだけ見積もる。
    pub(crate) fn 大きさを見積もる(
        &self, 範囲: 置ける範囲
    ) -> 大きさの見積もり {
        let 部品 = self.egui部品を組む();
        let Some(元の大きさ) = 部品.size() else {
            return 大きさの見積もり::見積もれない;
        };
        let 使える大きさ = match (範囲.幅, 範囲.高さ) {
            (長さの上限::上限(幅), 長さの上限::上限(高さ)) => {
                egui::vec2(幅.eguiへ渡す値(), 高さ.eguiへ渡す値())
            }
            _ if self.表示寸法指定.is_some() => egui::Vec2::INFINITY,
            _ => return 大きさの見積もり::見積もれない,
        };
        大きさの見積もり::大きさ(縦横の論理画素::eguiの大きさから作る(
            部品.calc_size(使える大きさ, Some(元の大きさ)),
        ))
    }

    pub(crate) fn 描画する(&self, ui: &mut egui::Ui) -> egui::Response {
        ui.add(self.egui部品を組む())
    }

    pub(crate) fn egui部品を組む(&self) -> egui::Image<'static> {
        let 部分 = self.描く部分指定.unwrap_or(割合で表した矩形::全体);
        let mut 部品 = match &self.出所 {
            画像の出所::URI(文字列) => egui::Image::from_uri(文字列.clone()),
            画像の出所::テクスチャ(テクスチャ) => egui::Image::from_texture(
                部分.描く部分の大きさを持つテクスチャ(テクスチャ.eguiへ渡す値()),
            ),
        }
        .uv(self.向き.uvへ写す(部分.eguiのuvへ渡す値()));
        if let Some(幅) = self.最大幅指定 {
            部品 = 部品.max_width(幅.eguiへ渡す値());
        }
        if let Some(収め方) = self.表示寸法指定 {
            部品 = 収め方.egui部品へ反映する(部品);
        }
        部品
    }
}
