//! 塊の名前の描き方。塊のうち行の並びの中に見えている部分の左から、内側の空きを空けて名前を1行で描く。
//! 名前が入りきらなければ末尾を「…」にして切り、見えている部分の幅が `名前を描く最も狭い幅` より狭ければ描かない。
//! 見えている部分の左から描くのは、全体の範囲の左へはみ出した塊でも名前が見えるようにするためである。
//! 文字の色は、選んでいない塊にはテーマの部品の文字色、選んでいる塊にはテーマの選択の縁の色（選択の地の上の文字の色）を使う。

use super::row::塊の選択状態;
use crate::measure::{画素, 論理画素};

const 名前の左右の空き: 論理画素 = 画素(4.0);
const 名前を描く最も狭い幅: 論理画素 = 画素(12.0); // 「…」1文字が入る程度の幅。これより狭い塊は名前を描かない

// 塊の名前の描き方とは、選んでいない塊と選んでいる塊の名前の文字の色と、名前の字の組のことである。
pub(super) struct 塊の名前の描き方 {
    文字色: egui::Color32,
    選んでいる塊の文字色: egui::Color32,
    字: egui::FontId,
}

impl 塊の名前の描き方 {
    pub(super) fn from見た目(見た目: &egui::Visuals, 字: egui::FontId) -> Self {
        Self {
            文字色: 見た目.widgets.inactive.text_color(),
            選んでいる塊の文字色: 見た目.selection.stroke.color,
            字,
        }
    }

    // 見えている部分の矩形の中に名前を描く。描き手は見えている部分で切り取ってあること。
    pub(super) fn 描く(
        &self,
        描き手: &egui::Painter,
        見えている部分: egui::Rect,
        名前: &str,
        選択状態: 塊の選択状態,
    ) {
        let 空き = 名前の左右の空き.eguiへ渡す値();
        let 使える幅 = 見えている部分.width() - 空き * 2.0;
        if 名前.is_empty() || 使える幅 < 名前を描く最も狭い幅.eguiへ渡す値() {
            return;
        }
        let 色 = match 選択状態 {
            塊の選択状態::選んでいない => self.文字色,
            塊の選択状態::選んでいる => self.選んでいる塊の文字色,
        };
        let mut 組み方 =
            egui::text::LayoutJob::simple_singleline(名前.to_string(), self.字.clone(), 色);
        組み方.wrap = egui::text::TextWrapping::truncate_at_width(使える幅);
        let 並べた文字 = 描き手.layout_job(組み方);
        let 左上 = egui::pos2(
            見えている部分.left() + 空き,
            見えている部分.center().y - 並べた文字.size().y / 2.0,
        );
        描き手.galley(左上, 並べた文字, 色);
    }
}
