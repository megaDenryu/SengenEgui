//! スタイルの egui への適用。文字の装飾と、背景・余白・枠線を持つ枠での包み込みの2系統。

use crate::measure::{拡大率, 画素, 論理画素};
use crate::style::{スタイル, 枠線の線種};

type 文字を飾る手続き = fn(egui::RichText) -> egui::RichText;

impl スタイル {
    /// 文字系の指定を egui の文字表現へ写す。
    pub(crate) fn 文字へ適用する(&self, 文字: egui::RichText) -> egui::RichText {
        let mut 結果 = 文字;
        if let Some(大きさ) = self.文字サイズ {
            結果 = 結果.size(大きさ.eguiへ渡す値());
        }
        if let Some(色) = self.文字色 {
            結果 = 結果.color(色);
        }
        結果 = self.文字の飾りを適用する(結果);
        結果
    }

    /// この装飾で描く文字の1行の高さ（論理画素）。書体は `文字へ適用する` と同じ規則で決める（等幅の指定なら等幅の書体、文字サイズの指定があればその大きさ、
    /// どちらも無ければボタンの文字の書体）。部品の大きさより先に決まる値であり、ボタンの高さを求める式の入力になる。
    /// 丸め方は `calc書体の物理画素へ丸めた1行の高さ` と同じである。
    pub(crate) fn calc文字の1行の高さ(&self, ui: &egui::Ui) -> 論理画素 {
        calc書体の物理画素へ丸めた1行の高さ(ui, &self.ボタンの文字の書体(ui.style()))
    }

    /// この装飾で描くボタンの文字の書体。等幅の指定なら等幅の書体、そうでなければボタンの文字の書体であり、文字サイズの指定があればその大きさにする。
    /// 描くときの `calc文字の1行の高さ` と、描く前に大きさを見積もるときが、同じ書体を読むために使う。
    pub(crate) fn ボタンの文字の書体(&self, 様式: &egui::Style) -> egui::FontId {
        let 文字の様式 = if self.等幅 == Some(true) {
            egui::TextStyle::Monospace
        } else {
            egui::TextStyle::Button
        };
        let mut 書体 = 文字の様式.resolve(様式);
        if let Some(大きさ) = self.文字サイズ {
            書体.size = 大きさ.eguiへ渡す値();
        }
        書体
    }

    fn 文字の飾りを適用する(&self, 文字: egui::RichText) -> egui::RichText {
        let 真偽の飾り一覧: [(Option<bool>, 文字を飾る手続き); 6] = [
            (self.太字, egui::RichText::strong),
            (self.等幅, egui::RichText::monospace),
            (self.斜体, egui::RichText::italics),
            (self.下線, egui::RichText::underline),
            (self.取り消し線, egui::RichText::strikethrough),
            (self.弱い, egui::RichText::weak),
        ];
        真偽の飾り一覧.into_iter().fold(文字, |文字, (指定, 飾る)| {
            if 指定 == Some(true) {
                飾る(文字)
            } else {
                文字
            }
        })
    }

    /// 部品の間隔の指定があれば、渡された Ui の隣り合う部品の間隔を置き換える。渡す Ui は容器の内側の Ui にし、
    /// 容器の外の並びへ漏らさない。
    pub(crate) fn 部品の間隔を適用する(&self, ui: &mut egui::Ui) {
        if let Some(間隔) = self.部品の間隔 {
            ui.spacing_mut().item_spacing = 間隔.eguiへ渡す値();
        }
    }

    pub(super) fn 枠が要る(&self) -> bool {
        self.背景色.is_some()
            || self.背景色のテーマ指定.is_some()
            || self.内余白.is_some()
            || self.外余白.is_some()
            || self.角丸.is_some()
            || self.枠線色.is_some()
            || self.辺の枠線.is_some()
            || self.影.is_some()
            || self.ホバーの背景色.is_some()
    }

    /// 元の枠へ、枠系の指定のある項目だけを上書きした枠を返す。指定の無い項目は元の枠のまま残す。
    /// 枠線の色をテーマから読む指定は、渡された egui の見た目から色を決める。
    pub(crate) fn 枠の指定を重ねる(
        &self,
        元の枠: egui::Frame,
        見た目: &egui::Visuals,
    ) -> egui::Frame {
        let mut 枠 = 元の枠;
        if let Some(色) = self.塗る色を取得する(見た目) {
            枠 = 枠.fill(色);
        }
        if let Some(余白) = self.内余白 {
            枠 = 枠.inner_margin(余白.eguiへ渡す値());
        }
        if let Some(余白) = self.外余白 {
            枠 = 枠.outer_margin(余白.eguiへ渡す値());
        }
        if let Some(丸み) = self.角丸 {
            枠 = 枠.corner_radius(egui::CornerRadius::same(丸み.eguiへ渡す値()));
        }
        if let Some(影) = self.影 {
            枠 = 枠.shadow(影.eguiへ渡す値());
        }
        let 実線か = self.枠線の線種 != Some(枠線の線種::破線);
        if let (true, Some(色)) = (実線か, self.枠線の色を決める(見た目)) {
            let 太さ = self.枠線太さ.unwrap_or(画素(1.0));
            枠 = 枠.stroke(egui::Stroke::new(太さ.eguiへ渡す値(), 色));
        }
        枠
    }
}

/// 書体の1行の高さ（論理画素）。egui がボタンの文字を並べるとき、書体の行の高さを物理画素の整数へ丸めて文字の高さにする
/// （`epaint/src/text/text_layout.rs` の `galley_from_rows`）ので、同じ丸めをして、実際に並んだ文字の高さと一致させる。
/// 文字を並べた後の出力は 1/32 論理画素へも丸められる（`galley.round_output_to_gui`）ので、その丸めも通す。
/// 物理画素への丸めに使う表示倍率は `拡大率` を通し、範囲外は等倍にする。
/// 文字をこの丸めで並べる部品（ボタンと数値入力のボタンの姿）の高さの式が使う。
pub(crate) fn calc書体の物理画素へ丸めた1行の高さ(
    ui: &egui::Ui,
    書体: &egui::FontId,
) -> 論理画素 {
    calc_eguiの本体で書体の物理画素へ丸めた1行の高さ(ui.ctx(), 書体)
}

/// `calc書体の物理画素へ丸めた1行の高さ` と同じ式を、Ui を持たずに egui の本体から計算する。描く前の見積もりが、描くときと同じ丸めを通すために使う。
pub(crate) fn calc_eguiの本体で書体の物理画素へ丸めた1行の高さ(
    eguiの本体: &egui::Context,
    書体: &egui::FontId,
) -> 論理画素 {
    let 拡大率 =
        拡大率::範囲外なら等倍にして生成する(eguiの本体.pixels_per_point()).eguiへ渡す値();
    let 書体の行の高さ = eguiの本体.fonts(|文字の書体| 文字の書体.row_height(書体));
    let 物理画素へ丸めた高さ = (書体の行の高さ * 拡大率).round() / 拡大率;
    論理画素::生成する(egui::emath::GuiRounding::round_ui(物理画素へ丸めた高さ))
}
