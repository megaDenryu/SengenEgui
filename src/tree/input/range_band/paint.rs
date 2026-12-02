//! 区間スライダーの描き方。帯の領域に全体の背景と区間の塗りと開始・終了のつまみを、上の領域から帯の領域の下端まで位置の印を描く。
//! 色は、装飾の指定があればそれを、無ければテーマの見た目から取る。区間の塗りはテーマの選択の背景色（強調色）である。
//! 開始が終了を超えた値を受け取ったときは区間を塗らず、2つのつまみだけを描く。部品は値を入れ替えて見せない。
//! 入れ替えて塗ると、利用する側の値が壊れていることが画面から分からなくなるためである。
//! 全体の範囲の外の値のつまみと位置の印の頭は、帯の端に、外を指す三角で描く。端にちょうどある値の形（縦の棒と下向きの三角）と
//! 見分けられるようにし、範囲の外の値を端の値と取り違えさせないためである。

use super::hit::今の区間と位置;
use super::layout::区間スライダーの配置;
use crate::measure::{帯の値, 画素, 論理画素};
use crate::style::スタイル;

const つまみの幅: 論理画素 = 画素(6.0);
const 外を指す三角の長さ: 論理画素 = 画素(6.0);
const 位置の印の頭の半幅: 論理画素 = 画素(5.0);
const 位置の印の線の太さ: 論理画素 = 画素(2.0);
const 角の丸み: 論理画素 = 画素(2.0);

// 区間スライダーの描き方とは、帯の背景・区間・つまみ・位置の印の色の組のことである。
pub(super) struct 区間スライダーの描き方 {
    背景色: egui::Color32,
    区間の色: egui::Color32,
    つまみの色: egui::Color32,
    位置の印の色: egui::Color32,
}

impl 区間スライダーの描き方 {
    // 装飾の背景色を帯の背景へ、枠線色をつまみへ、文字色を位置の印へ当て、指定の無い項目をテーマの見た目から埋める。
    pub(super) fn 装飾と見た目から作る(
        装飾: スタイル, 見た目: &egui::Visuals
    ) -> Self {
        Self {
            背景色: 装飾
                .塗る色を取得する(見た目)
                .unwrap_or(見た目.extreme_bg_color),
            区間の色: 見た目.selection.bg_fill,
            つまみの色: 装飾
                .枠線の色を決める(見た目)
                .unwrap_or(見た目.strong_text_color()),
            位置の印の色: 装飾.文字色.unwrap_or(見た目.strong_text_color()),
        }
    }

    pub(super) fn 描く(
        &self,
        描き手: &egui::Painter,
        配置: &区間スライダーの配置,
        値: 今の区間と位置,
    ) {
        let 帯 = 配置.帯の領域;
        描き手.rect_filled(帯, 角の丸み.eguiへ渡す値(), self.背景色);
        let 開始の横 = 配置.目盛り.値から横の位置を求める(値.開始).eguiへ渡す値();
        let 終了の横 = 配置.目盛り.値から横の位置を求める(値.終了).eguiへ渡す値();
        if 値.開始 <= 値.終了 {
            let 区間 = egui::Rect::from_x_y_ranges(開始の横..=終了の横, 帯.y_range());
            描き手.rect_filled(区間, 0.0, self.区間の色);
        }
        for つまみの値 in [値.開始, 値.終了] {
            self.つまみを描く(描き手, 配置, つまみの値);
        }
        if let Some(位置) = 値.位置 {
            self.位置の印を描く(描き手, 配置, 位置);
        }
    }

    fn つまみを描く(
        &self, 描き手: &egui::Painter, 配置: &区間スライダーの配置, 値: 帯の値
    ) {
        let 帯 = 配置.帯の領域;
        let 横 = 配置.目盛り.値から横の位置を求める(値).eguiへ渡す値();
        let 向き = 配置.目盛り.全体().位置関係(値);
        if let Some(三角) = 区間スライダーの配置::外を指す三角(
            横,
            向き,
            帯.y_range(),
            外を指す三角の長さ,
        ) {
            描き手.add(egui::Shape::convex_polygon(
                三角,
                self.つまみの色,
                egui::Stroke::NONE,
            ));
            return;
        }
        let 大きさ = egui::vec2(つまみの幅.eguiへ渡す値(), 帯.height());
        let つまみ = egui::Rect::from_center_size(egui::pos2(横, 帯.center().y), 大きさ);
        描き手.rect_filled(つまみ, 角の丸み.eguiへ渡す値(), self.つまみの色);
    }

    fn 位置の印を描く(
        &self,
        描き手: &egui::Painter,
        配置: &区間スライダーの配置,
        値: 帯の値,
    ) {
        let 頭 = 配置.位置の印の頭の領域;
        let 横 = 配置.目盛り.値から横の位置を求める(値).eguiへ渡す値();
        let 線 = egui::Stroke::new(位置の印の線の太さ.eguiへ渡す値(), self.位置の印の色);
        描き手.vline(横, 頭.bottom()..=配置.帯の領域.bottom(), 線);
        let 半幅 = 位置の印の頭の半幅.eguiへ渡す値();
        let 向き = 配置.目盛り.全体().位置関係(値);
        let 三角 = 区間スライダーの配置::外を指す三角(
            横,
            向き,
            頭.y_range(),
            位置の印の頭の半幅 * 2.0,
        )
        .unwrap_or_else(|| {
            vec![
                egui::pos2(横 - 半幅, 頭.top()),
                egui::pos2(横 + 半幅, 頭.top()),
                egui::pos2(横, 頭.bottom()),
            ]
        });
        描き手.add(egui::Shape::convex_polygon(
            三角,
            self.位置の印の色,
            egui::Stroke::NONE,
        ));
    }
}
