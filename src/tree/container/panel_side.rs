//! パネルの位置と、それを egui のパネルの種類へ写す対応表と、種類ごとの既定の枠と、置いたパネルが画面の縁に付くかの判定。パネル型の描画が使う。

use crate::measure::{画素, 論理画素};

// パネルの辺と根の中央パネルの中身の辺が重なるとみなす差。座標の端数の丸めで生じる差を許し、目に見える半画素のずれは許さない。
const 辺が重なるとみなす差: 論理画素 = 画素(0.5);

/// パネルの位置とは、親の領域のどの縁に固定するか、または中央を埋めるかの区別のことである。
#[derive(Clone, Copy)]
pub enum パネルの位置 {
    /// 上の縁に固定する。
    上,
    /// 下の縁に固定する。
    下,
    /// 左の縁に固定する。
    左,
    /// 右の縁に固定する。
    右,
    /// 縁のパネルが残した領域を埋める。
    中央,
}

/// 縁の種類とは、パネルの位置を egui のパネルの種類へ写した区別のことである。
#[derive(Clone, Copy)]
pub(super) enum 縁の種類 {
    左右(egui::panel::Side),
    上下(egui::panel::TopBottomSide),
    中央,
}

impl パネルの位置 {
    pub(super) fn 縁の種類へ変換する(self) -> 縁の種類 {
        match self {
            Self::左 => 縁の種類::左右(egui::panel::Side::Left),
            Self::右 => 縁の種類::左右(egui::panel::Side::Right),
            Self::上 => 縁の種類::上下(egui::panel::TopBottomSide::Top),
            Self::下 => 縁の種類::上下(egui::panel::TopBottomSide::Bottom),
            Self::中央 => 縁の種類::中央,
        }
    }
}

impl 縁の種類 {
    /// egui がパネルの種類ごとに使う既定の枠（テーマの地の色と既定の内余白）。装飾はこの枠へ上書きする。
    pub(super) fn 既定の枠(&self, 見た目: &egui::Style) -> egui::Frame {
        match self {
            Self::左右(_) | Self::上下(_) => egui::Frame::side_top_panel(見た目),
            Self::中央 => egui::Frame::central_panel(見た目),
        }
    }

    /// 置いたパネルが画面の縁に付くか。画面の縁に付くとは、パネルの位置の側の辺が、根の中央パネル(egui の本体へ置いた中央パネル)の中身の同じ側の辺と重なることである。
    /// 親の Ui が、根の中央パネルのほかに、パネル・ウィンドウ・モーダル・メニュー・スクロールする領域などの中にあるときと、中央の区画は、付かない。
    /// 浮かぶ物を置ける領域は、付くパネルだけを除く(`パネルを置いた後の残り`)。
    pub(super) fn 画面の縁に付くか(
        self, 親: &egui::Ui, パネルの矩形: egui::Rect
    ) -> bool {
        let Some(根の中身) = 根の中央パネルの中身の矩形(親) else {
            return false;
        };
        let 辺の差 = match self {
            Self::左右(egui::panel::Side::Left) => パネルの矩形.left() - 根の中身.left(),
            Self::左右(egui::panel::Side::Right) => パネルの矩形.right() - 根の中身.right(),
            Self::上下(egui::panel::TopBottomSide::Top) => パネルの矩形.top() - 根の中身.top(),
            Self::上下(egui::panel::TopBottomSide::Bottom) => {
                パネルの矩形.bottom() - 根の中身.bottom()
            }
            Self::中央 => return false,
        };
        辺の差.abs() < 辺が重なるとみなす差.eguiへ渡す値()
    }
}

// 親の Ui から根までをたどり、根の中央パネルの中身の矩形(中央パネルの枠の内側)を返す。
// たどった Ui の種類が、無い・枠・中央パネル1つだけでないとき(縁のパネル・浮かぶ物・スクロールする領域の中や、2つ目の中央パネルの中)は None を返す。
fn 根の中央パネルの中身の矩形(親: &egui::Ui) -> Option<egui::Rect> {
    let mut 中身 = None;
    let mut 子の矩形 = None;
    for 祖先のui in 親.stack().iter() {
        match 祖先のui.kind() {
            None | Some(egui::UiKind::Frame) => {}
            Some(egui::UiKind::CentralPanel) if 中身.is_none() => {
                中身 = Some(子の矩形.unwrap_or(祖先のui.max_rect));
            }
            Some(_) => return None,
        }
        子の矩形 = Some(祖先のui.max_rect);
    }
    中身
}
