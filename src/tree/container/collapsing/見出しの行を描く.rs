//! 見出しの行を描く。担当する工程は、見出しの見た目から、見出しの1行を置き、反応と開閉の状態を決め、描き終えた1行の反応と開閉の状態を返す1つの計算である。
//! 受け取るのは描く Ui と、取った場所（描き手が当たっているか）である。返すのは、1行の反応と、見出しの行の矩形（文字の矩形と、文字の下に空けた高さを含む）と、egui の折り畳みの状態である。
//! 描き手が当たっていれば地は塗らず（地は描き手が描く）、描き手が見出しの文字の下に空ける高さを答えれば、その高さだけ1行を下へ伸ばす。
//! egui の `CollapsingHeader` は、意味の記号を開閉の印と文字の間に置けず、地を行の幅いっぱいに塗るかを egui の全体の設定（`collapsing_header_frame`）に任せている。
//! そのため、egui の折り畳みの状態（`CollapsingState`）を使い、1行を `CollapsingHeader` と同じ置き方で自分で組む。行のどこを押しても開閉する。
//! 見出しの地と幅は `装飾` だけで決め、egui の全体の設定 `collapsing_header_frame` には従わない。
//! 1行へ描く手順は `見出しの行を塗る.rs` にある。

use std::sync::Arc;

use egui::collapsing_header::CollapsingState;

use super::行の中身def::行の中身;
use super::見出しの見た目def::見出しの見た目;
use crate::measure::論理画素;
use crate::tree::display::icon::一辺の大きさ;
use crate::tree::区画の測り方list::区画の測り方List;
use crate::部品の描き手の差し替え::{
    取った場所, 描かれた文字, 見出しの行の矩形
};

impl 見出しの見た目 {
    /// 見出しの1行を置いて描き、1行の反応と見出しの行の矩形と開閉の状態を返す。描き手が当たっているとき、地は塗らない（地は描き手が描く）。
    /// 地を塗る装飾があれば、1行は egui の全体の設定に依らず、使える幅いっぱいに広がる。
    pub(super) fn 描く(
        &self,
        ui: &mut egui::Ui,
        場所: &取った場所,
    ) -> (egui::Response, 見出しの行の矩形, CollapsingState) {
        let 識別子 = ui.make_persistent_id(egui::Id::new(self.識別子の素()));
        let 利用できる幅 = ui.available_rect_before_wrap().width();
        let 中身 = 行の中身 {
            組版: self.文字を組む(ui, 利用できる幅),
            記号の一辺: self.前のアイコン.map(|_| {
                self.前のアイコンの一辺指定
                    .unwrap_or_else(|| 一辺の大きさ(ui, &self.装飾値))
            }),
        };
        let 文字の下に空けた高さ = 場所
            .見出しの文字の下に空ける高さ(論理画素::生成する(中身.組版.size().x))
            .map(|高さ| 高さ.大きい方(論理画素::ゼロ));
        let 下の空き = 文字の下に空けた高さ
            .unwrap_or(論理画素::ゼロ)
            .eguiへ渡す値();
        let (_, 行の矩形) =
            ui.allocate_space(self.行の大きさ(ui, &中身, 利用できる幅) + egui::vec2(0.0, 下の空き));
        let 中身の矩形 = 行の矩形.with_max_y(行の矩形.max.y - 下の空き);
        let 文字の矩形 = 中身.文字の矩形(ui, 中身の矩形);
        区画の測り方List::使った矩形を足す(ui, 行の矩形);
        let mut 反応 = ui.interact(行の矩形, 識別子, egui::Sense::click());
        let mut 状態 =
            CollapsingState::load_with_default_open(ui.ctx(), 識別子, self.既定で開く指定);
        if 反応.clicked() {
            状態.toggle(ui);
            反応.mark_changed();
        }
        反応.widget_info(|| {
            egui::WidgetInfo::labeled(
                egui::WidgetType::CollapsingHeader,
                ui.is_enabled(),
                中身.組版.text(),
            )
        });
        let mut 描いた文字の色 = None;
        if ui.is_rect_visible(行の矩形) {
            if !場所.任せるか() {
                self.地を塗る(ui, &反応);
            }
            let 開き具合 = 状態.openness(ui.ctx());
            let (不正, 色) =
                self.中身を描く(ui, &反応, 中身の矩形, 文字の矩形, &中身, 開き具合);
            描いた文字の色 = Some(色.gamma_multiply(ui.painter().opacity()));
            if let Some(不正) = 不正 {
                反応 = 反応.on_hover_text(不正.to_string());
            }
        }
        let 矩形 = 見出しの行の矩形 {
            行: 行の矩形,
            文字: 描かれた文字 {
                矩形: 文字の矩形,
                色: 描いた文字の色,
            },
            文字の下に空けた高さ,
        };
        (反応, 矩形, 状態)
    }

    fn 文字を組む(&self, ui: &egui::Ui, 折り返す幅: f32) -> Arc<egui::Galley> {
        let 文字 = self
            .装飾値
            .文字へ適用する(egui::RichText::new(self.見出し.clone()));
        egui::WidgetText::from(文字).into_galley(
            ui,
            Some(egui::TextWrapMode::Extend),
            折り返す幅,
            egui::TextStyle::Button,
        )
    }

    /// 置く1行の大きさ。内容の大きさを、操作部品の最小の大きさより小さくしない。
    /// 地を塗る装飾があるときだけ、幅は使える幅いっぱいにする。
    fn 行の大きさ(
        &self, ui: &egui::Ui, 中身: &行の中身, 利用できる幅: f32
    ) -> egui::Vec2 {
        let 内容 = 中身.内容の大きさ(ui);
        let 地を塗るか = self.装飾値.塗る色を取得する(ui.visuals()).is_some();
        let 幅 = if 地を塗るか {
            内容.x.max(利用できる幅)
        } else {
            内容.x
        };
        egui::vec2(幅, 内容.y).max(ui.spacing().interact_size)
    }
}
