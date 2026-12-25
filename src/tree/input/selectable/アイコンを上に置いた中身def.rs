//! @external egui 0.32.3 の `Button` は、画像と文字を横にしか並べない。中身の無い `Button` を土台にして、アイコンと文字を土台の上へ自分で描く。
//! @contract 面・枠・押した反応・キーボードの焦点は、土台が egui のボタンと同じに受け持つ。

use std::sync::Arc;

use crate::measure::{縦横の論理画素, 論理画素, 長さの上限};
use crate::style::スタイル;
use crate::tree::input::ボタンの中身の寄せkind::寄せを決めたボタン;
use crate::tree::input::文字の上に置く画像の寸法def::文字の上に置く画像の寸法;
use crate::tree::文字の折り返し方Kind;
use crate::tree::文字の計測def::文字の計測;

pub(super) struct アイコンを上に置いた中身<'a> {
    pub(super) 画像: egui::Image<'static>,
    pub(super) 状態の文字の色で塗るか: bool,
    pub(super) 画像の寸法: 文字の上に置く画像の寸法,
    pub(super) 文字: &'a str,
    pub(super) 装飾: スタイル,
    pub(super) 選ばれているか: bool,
}

impl アイコンを上に置いた中身<'_> {
    /// @contract `土台` は中身の無いボタンである。余白は、置く時点の `ui` の `button_padding` を使うので、装飾と描き手の内余白を当てた後の `ui` を渡す。
    pub(super) fn 土台へ置く(
        self,
        土台: 寄せを決めたボタン,
        最小幅: 論理画素,
        ui: &mut egui::Ui,
    ) -> egui::Response {
        let 余白 = egui::Margin::from(ui.spacing().button_padding).sum();
        let 並べた文字 = self.並べた文字(ui, 論理画素::生成する(余白.x));
        let 中身の大きさ =
            self.画像の寸法
                .calc中身の大きさ(縦横の論理画素::eguiの大きさから作る(
                    並べた文字.size(),
                ));
        let 全体の大きさ = 中身の大きさ.eguiへ渡す値() + 余白;
        let 最小の大きさ = egui::vec2(
            全体の大きさ.x.max(最小幅.eguiへ渡す値()),
            全体の大きさ.y,
        );
        let 反応 = 土台
            .with土台(|部品| 部品.min_size(最小の大きさ))
            .置く(ui, true);
        // @external 中身の無い土台は、読み上げの名前を持たない。`widget_info` は、同じ部品へ後から渡した名前が残る。
        反応.widget_info(|| {
            egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), self.文字)
        });
        if ui.is_rect_visible(反応.rect) {
            self.描く(ui, &反応, 並べた文字, 中身の大きさ);
        }
        反応
    }

    fn 並べた文字(
        &self, ui: &egui::Ui, 横の余白の合計: 論理画素
    ) -> Arc<egui::Galley> {
        文字の計測::from描くui(ui).中央にそろえて並べたボタンの文字(
            self.文字,
            &self.装飾,
            文字の折り返し方Kind::外のUiの折り返し方に従う,
            長さの上限::上限(論理画素::生成する(ui.available_width()))
                .長さを除く(横の余白の合計),
        )
    }

    // @contract 最小幅や配置で土台が中身より大きくなっても、中身は土台の中央に置く。
    fn 描く(
        self,
        ui: &egui::Ui,
        反応: &egui::Response,
        並べた文字: Arc<egui::Galley>,
        中身の大きさ: 縦横の論理画素,
    ) {
        let 文字の色 = ui
            .style()
            .interact_selectable(反応, self.選ばれているか)
            .text_color();
        let 中身の矩形 = egui::Align2::CENTER_CENTER
            .align_size_within_rect(中身の大きさ.eguiへ渡す値(), 反応.rect);
        let 画像の矩形 = egui::Align2::CENTER_TOP
            .align_size_within_rect(self.画像の寸法.大きさ.eguiへ渡す値(), 中身の矩形);
        let 画像 = if self.状態の文字の色で塗るか {
            self.画像.tint(文字の色)
        } else {
            self.画像
        };
        画像.paint_at(ui, 画像の矩形);
        // @external 行ごとに中央へそろえた文字は、左端でなく横の中央を原点にして並ぶ。
        let 文字の位置 = egui::pos2(
            中身の矩形.center().x,
            中身の矩形.bottom() - 並べた文字.size().y,
        );
        ui.painter().galley(文字の位置, 並べた文字, 文字の色);
    }
}
