//! 描き手が受け取った文字の矩形を控えるテストの共通部。控える描き手と、木を描いて控えた値と最後のフレームの図形を返す関数。

use std::sync::{Arc, Mutex};

use egui::{Rect, Shape};
use sengen_egui::{
    eguiの図形, ノード, 部品の描き手, 部品の描き手を適用する, 部品を描く材料
};

type 控えの置き場 = Arc<Mutex<Vec<Option<Rect>>>>;

/// 文字の矩形を控える描き手とは、地と輪郭を描くたびに、材料の文字の矩形を控える描き手のことである。何も描かない。
struct 文字の矩形を控える描き手 {
    控え: 控えの置き場,
}

impl 部品の描き手 for 文字の矩形を控える描き手 {
    fn 地と輪郭を描く(
        &self, 材料: &部品を描く材料<'_>, _描画先: &mut Vec<eguiの図形>
    ) {
        if let Ok(mut 控え) = self.控え.lock() {
            控え.push(材料.文字の矩形().map(|矩形| 矩形.eguiへ渡す値()));
        }
    }
}

/// 木を10フレーム描き、描き手が最後に受け取った文字の矩形と、最後のフレームの図形を返す。
/// 木は、描き手が当たる部品を1つだけ持つ。描き手が1度も呼ばれなければ試験を止める。
pub fn 描き手が受け取った文字の矩形と図形(
    木を組む: &dyn Fn() -> ノード<()>,
) -> (Option<Rect>, Vec<Shape>) {
    let 控え: 控えの置き場 = Arc::default();
    let eguiの本体 = egui::Context::default();
    部品の描き手を適用する(
        &eguiの本体,
        Arc::new(文字の矩形を控える描き手 {
            控え: Arc::clone(&控え),
        }),
    );
    let 図形list = super::部品の描き手test準備::描いた図形(&eguiの本体, 木を組む);
    match 控え.lock().map(|控え| 控え.last().copied()) {
        Ok(Some(受け取った矩形)) => (受け取った矩形, 図形list),
        _ => panic!("描き手は地と輪郭を描くために呼ばれていない"),
    }
}

/// egui が描いた、指定の文字列の文字の矩形（文字の図形の位置と、文字の配置の大きさ）。文字の図形が無ければ試験を止める。
pub fn 描いた文字の矩形(図形list: &[Shape], 文字列: &str) -> Rect {
    for 図形 in 図形list {
        if let Shape::Text(文字) = 図形
            && 文字.galley.text() == 文字列
        {
            return Rect::from_min_size(文字.pos, 文字.galley.size());
        }
    }
    panic!("文字列「{文字列}」を描いた文字の図形が無い")
}
