//! 部品の描き手のテストの共通部。部品の種類ごとに見分けられる色の矩形を描く描き手と、出力の図形からその矩形と文字の位置を読む関数。
//! 描き手が描く矩形は、部品の矩形をそのまま塗る。群には、群の全体の矩形に加えて項目ごとの矩形を、選ばれているかで色を変えて塗る。

use std::sync::Arc;

use egui::{Color32, Rect, Shape};
use sengen_egui::{
    eguiの図形, ノード, 部品の描き手, 部品の描き手を適用する, 部品の種類, 部品を描く材料,
};

pub const ボタンの色: Color32 = Color32::from_rgb(1, 10, 10);
pub const アイコンのボタンの色: Color32 = Color32::from_rgb(2, 10, 10);
pub const チェックの箱の色: Color32 = Color32::from_rgb(3, 10, 10);
pub const ダイアログの色: Color32 = Color32::from_rgb(4, 10, 10);
pub const 連結したボタンの色: Color32 = Color32::from_rgb(5, 10, 10);
pub const 切り替えの群の色: Color32 = Color32::from_rgb(6, 10, 10);
pub const 選ばれていない項目の色: Color32 = Color32::from_rgb(7, 10, 10);
pub const 選ばれている項目の色: Color32 = Color32::from_rgb(8, 10, 10);
/// 状態が選ばれているとき、部品の矩形に重ねて塗る色。
pub const 選ばれている部品の色: Color32 = Color32::from_rgb(9, 10, 10);
/// 状態が乗っているとき、部品の矩形に重ねて塗る色。
pub const 乗っている状態の部品の色: Color32 = Color32::from_rgb(13, 10, 10);
/// 状態が押しているとき、部品の矩形に重ねて塗る色。
pub const 押している状態の部品の色: Color32 = Color32::from_rgb(14, 10, 10);
/// 状態が入力中のとき、部品の矩形に重ねて塗る色。
pub const 入力中の状態の部品の色: Color32 = Color32::from_rgb(15, 10, 10);
pub const 入力欄の色: Color32 = Color32::from_rgb(10, 20, 30);
pub const 選択欄の色: Color32 = Color32::from_rgb(11, 20, 30);
pub const 折り畳み見出しの色: Color32 = Color32::from_rgb(12, 20, 30);

/// テストの描き手とは、種類ごとの色で部品の矩形を塗る描き手のことである。
pub struct テストの描き手;

impl 部品の描き手 for テストの描き手 {
    fn 地と輪郭を描く(
        &self, 材料: &部品を描く材料<'_>, 描画先: &mut Vec<eguiの図形>
    ) {
        let 矩形 = 材料.矩形().eguiへ渡す値();
        描画先.push(Shape::rect_filled(矩形, 0.0, 種類の色(材料.種類())));
        if 材料.状態().選ばれているか() {
            描画先.push(Shape::rect_filled(矩形, 0.0, 選ばれている部品の色));
        }
        for (真か, 色) in [
            (材料.状態().乗っているか(), 乗っている状態の部品の色),
            (材料.状態().押しているか(), 押している状態の部品の色),
            (材料.状態().入力中か(), 入力中の状態の部品の色),
        ] {
            if 真か {
                描画先.push(Shape::rect_filled(矩形, 0.0, 色));
            }
        }
        if let 部品の種類::連結したボタン(項目list) | 部品の種類::切り替えの群(項目list) =
            材料.種類()
        {
            for 項目 in 項目list {
                let 色 = if 項目.状態().選ばれているか() {
                    選ばれている項目の色
                } else {
                    選ばれていない項目の色
                };
                描画先.push(Shape::rect_filled(項目.矩形().eguiへ渡す値(), 0.0, 色));
            }
        }
    }
}

fn 種類の色(種類: 部品の種類<'_>) -> Color32 {
    match 種類 {
        部品の種類::ボタン => ボタンの色,
        部品の種類::アイコンのボタン => アイコンのボタンの色,
        部品の種類::チェックの箱 => チェックの箱の色,
        部品の種類::ラジオボタン => Color32::from_rgb(16, 10, 10),
        部品の種類::メニューを開くボタン => Color32::from_rgb(17, 10, 10),
        部品の種類::ダイアログ => ダイアログの色,
        部品の種類::ウィンドウの題の行 => Color32::from_rgb(18, 10, 10),
        部品の種類::連結したボタン(_) => 連結したボタンの色,
        部品の種類::切り替えの群(_) => 切り替えの群の色,
        部品の種類::入力欄 => 入力欄の色,
        部品の種類::選択欄 => 選択欄の色,
        部品の種類::折り畳み見出し => 折り畳み見出しの色,
    }
}

/// テストの描き手を画面の全体へ適用した egui の本体。
pub fn 描き手を適用した本体() -> egui::Context {
    let eguiの本体 = egui::Context::default();
    部品の描き手を適用する(&eguiの本体, Arc::new(テストの描き手));
    eguiの本体
}

/// 木を10フレーム描き、最後のフレームの出力の図形を入れ子を開いて描く順に並べて返す。
/// 先のフレームは、次のフレームから見える配置を決めるためと、モーダルが淡く現れる間を過ぎるためだけに描く。
pub fn 描いた図形(
    eguiの本体: &egui::Context,
    木を組む: &dyn Fn() -> ノード<()>,
) -> Vec<Shape> {
    let mut 出力 = egui::FullOutput::default();
    for _ in 0..10 {
        出力 = super::output::入力を指定して描画する(
            eguiの本体,
            egui::RawInput::default(),
            木を組む,
        )
        .1;
    }
    super::shapes::平らな図形(&出力)
}

/// 指定の色で塗った矩形の位置の一覧を、描く順に返す。
pub fn 塗った矩形の位置(図形list: &[Shape], 色: Color32) -> Vec<Rect> {
    super::shapes::塗った矩形(図形list, 色)
        .into_iter()
        .map(|矩形の図形| 矩形の図形.rect)
        .collect()
}

/// 指定の色で塗った最初の矩形の、図形の一覧の中の位置。
pub fn 塗った矩形の順(図形list: &[Shape], 色: Color32) -> Option<usize> {
    図形list
        .iter()
        .position(|図形| matches!(図形, Shape::Rect(矩形) if 矩形.fill == 色))
}

/// 指定の文字列を描いた文字の、図形の一覧の中の位置。
pub fn 文字の順(図形list: &[Shape], 文字列: &str) -> Option<usize> {
    図形list
        .iter()
        .position(|図形| matches!(図形, Shape::Text(文字) if 文字.galley.text() == 文字列))
}

/// 描き手の図形が、同じ画面の指定の文字より、出力の前（先に描かれる側）にあるか。どちらかが無ければ偽を返す。
pub fn 描き手の図形が文字より先にあるか(
    図形list: &[Shape],
    色: Color32,
    文字列: &str,
) -> bool {
    match (塗った矩形の順(図形list, 色), 文字の順(図形list, 文字列)) {
        (Some(矩形), Some(文字)) => 矩形 < 文字,
        _ => false,
    }
}

/// egui のボタンが触っていないときの面を塗る色。描き手を当てた部品は、この色の矩形を描かない。
pub fn eguiのボタンの面の色(eguiの本体: &egui::Context) -> Color32 {
    eguiの本体.style().visuals.widgets.inactive.weak_bg_fill
}
