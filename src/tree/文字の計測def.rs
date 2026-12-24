//! 文字の計測。見積もりに使う、egui の書体で文字を並べた大きさと、書体の行の高さを計算する。
//! 描く Ui から写し取った egui の本体とスタイルと、文字の折り返し方の既定だけを持ち、文字を並べる以外の副作用は無い。

use std::sync::Arc;

use crate::measure::{縦横の論理画素, 論理画素, 長さの上限};
use crate::style::{
    calc_eguiの本体で書体の物理画素へ丸めた1行の高さ, スタイル
};
use crate::tree::文字の折り返し方Kind;

/// 文字の計測とは、描く Ui から写し取った egui の本体とスタイルと文字の折り返し方の既定の組であり、文字を並べた大きさと書体の行の高さを計算するものである。
/// 文字の折り返し方の既定は、選択肢 `外のUiの折り返し方に従う` を解く値であり、描くときに egui の `wrap_mode` を読むのと同じ値である。
#[derive(Clone)]
pub(crate) struct 文字の計測 {
    eguiの本体: egui::Context,
    eguiのスタイル: Arc<egui::Style>,
    文字の折り返し方の既定: egui::TextWrapMode,
}

impl 文字の計測 {
    /// 描く Ui から作る。Ui の読むだけの値を写し取り、Ui は持たない。
    pub(super) fn from描くui(ui: &egui::Ui) -> Self {
        Self {
            eguiの本体: ui.ctx().clone(),
            eguiのスタイル: Arc::clone(ui.style()),
            文字の折り返し方の既定: ui.wrap_mode(),
        }
    }

    /// 装飾が部品の間隔を置き換えた容器の中の子のための、egui のスタイルの間隔(`item_spacing`)だけを置き換えた計測。
    pub(super) fn with部品の間隔(&self, 間隔: 縦横の論理画素) -> Self {
        let mut スタイル = Arc::clone(&self.eguiのスタイル);
        Arc::make_mut(&mut スタイル).spacing.item_spacing = 間隔.eguiへ渡す値();
        Self {
            eguiのスタイル: スタイル,
            ..self.clone()
        }
    }

    /// 並べ方(egui の配置)の Ui の中で描かれる子のための計測。スタイルが文字の折り返し方を指定していれば元の計測のまま、
    /// 指定していなければ、egui の規則(縦か折り返す横の並びなら折り返す、折り返さない横の並びなら折り返さない)で、文字の折り返し方の既定を決め直す。
    pub(super) fn to並べ方の中の計測(&self, 配置: egui::Layout) -> Self {
        let 折り返し方 = match self.eguiのスタイル.wrap_mode {
            Some(指定) => 指定,
            None if 配置.is_vertical() || (配置.is_horizontal() && 配置.main_wrap()) => {
                egui::TextWrapMode::Wrap
            }
            None => egui::TextWrapMode::Extend,
        };
        Self {
            文字の折り返し方の既定: 折り返し方,
            ..self.clone()
        }
    }

    /// 描く Ui のスタイル。間隔(`text_edit_width`・`slider_width`・`combo_width` など)と書体の表を読むために使う。読むだけの共有参照である。
    pub(super) fn eguiのスタイル(&self) -> &egui::Style {
        &self.eguiのスタイル
    }

    /// 文字の折り返し方の既定。`外のUiの折り返し方に従う` を返すことはない。
    pub(super) fn 文字の折り返し方の既定(&self) -> 文字の折り返し方Kind {
        文字の折り返し方Kind::eguiの折り返し方から作る(
            self.文字の折り返し方の既定,
        )
    }

    /// 書体の行の高さ。描くときと同じ読み方(egui の `Fonts::row_height`)で求め、物理画素へは丸めない。
    pub(crate) fn calc書体の行の高さ(&self, 書体: &egui::FontId) -> 論理画素 {
        論理画素::生成する(self.eguiの本体.fonts(|書体の表| 書体の表.row_height(書体)))
    }

    /// 書体の行の高さを、描くときのボタンの文字と同じく物理画素へ丸めた高さ。数値入力のボタンの姿の高さの式が使う。
    pub(crate) fn calc書体の物理画素へ丸めた1行の高さ(
        &self,
        書体: &egui::FontId,
    ) -> 論理画素 {
        calc_eguiの本体で書体の物理画素へ丸めた1行の高さ(&self.eguiの本体, 書体)
    }

    /// 数の欄の桁数を決める、物理画素1つ分の論理画素の長さ。egui の `InputState::aim_radius` と同じ値である。
    pub(crate) fn 物理画素1つの長さ(&self) -> 論理画素 {
        論理画素::生成する(1.0 / self.eguiの本体.pixels_per_point())
    }

    /// 複数行テキスト入力の文字を、egui の `TextEdit` と同じ組み方(`LayoutJob::simple`)で並べた大きさを計算する。
    /// 折り返す幅は、文字を並べる幅の上限である。
    pub(crate) fn calcテキスト入力の文字の大きさ(
        &self,
        文字: &str,
        書体: &egui::FontId,
        折り返す幅: 論理画素,
    ) -> 縦横の論理画素 {
        let 組み方 = egui::text::LayoutJob::simple(
            文字.to_owned(),
            書体.clone(),
            egui::Color32::PLACEHOLDER,
            折り返す幅.eguiへ渡す値(),
        );
        縦横の論理画素::eguiの大きさから作る(self.並べる(組み方).size())
    }

    /// ボタンの書体で、行ごとに横の中央へそろえて並べた文字。描くときと、描く前に大きさを見積もるときの両方が使う。
    /// @external 並べた文字の原点は、左端でなく横の中央になる。
    pub(crate) fn 中央にそろえて並べたボタンの文字(
        &self,
        文字: &str,
        装飾: &スタイル,
        折り返し方: 文字の折り返し方Kind,
        折り返す幅: 長さの上限,
    ) -> Arc<egui::Galley> {
        self.並べる(egui::text::LayoutJob {
            halign: egui::Align::Center,
            ..self.文字の組み方(
                文字,
                装飾,
                egui::TextStyle::Button,
                折り返し方,
                折り返す幅,
            )
        })
    }

    /// 書体の種類を指定して並べた文字の大きさを計算する。文字表示(本文の書体)・ボタン(ボタンの書体)・数値入力(数値入力の書体)が、書体の種類を渡して使う。
    /// 折り返す幅は、文字を並べる幅の上限である。上限無しなら折り返さない幅で並べる。
    pub(crate) fn calc書体の種類を指定した文字の大きさ(
        &self,
        文字: &str,
        装飾: &スタイル,
        基準の書体: egui::TextStyle,
        折り返し方: 文字の折り返し方Kind,
        折り返す幅: 長さの上限,
    ) -> 縦横の論理画素 {
        let 組み方 =
            self.文字の組み方(文字, 装飾, 基準の書体, 折り返し方, 折り返す幅);
        縦横の論理画素::eguiの大きさから作る(self.並べる(組み方).size())
    }

    fn 並べる(&self, 組み方: egui::text::LayoutJob) -> Arc<egui::Galley> {
        self.eguiの本体
            .fonts(|書体の表| 書体の表.layout_job(組み方))
    }

    fn 文字の組み方(
        &self,
        文字: &str,
        装飾: &スタイル,
        基準の書体: egui::TextStyle,
        折り返し方: 文字の折り返し方Kind,
        折り返す幅: 長さの上限,
    ) -> egui::text::LayoutJob {
        let 飾った文字 = 装飾.文字へ適用する(egui::RichText::new(文字));
        let 部品の文字 = egui::WidgetText::from(飾った文字);
        let mut 組み方 = Arc::unwrap_or_clone(部品の文字.into_layout_job(
            &self.eguiのスタイル,
            egui::FontSelection::Style(基準の書体),
            egui::Align::LEFT,
        ));
        let 幅 = match 折り返す幅 {
            長さの上限::上限(長さ) => 長さ.eguiへ渡す値(),
            長さの上限::上限無し => f32::INFINITY,
        };
        match 折り返し方.to_egui().unwrap_or(self.文字の折り返し方の既定) {
            egui::TextWrapMode::Wrap => 組み方.wrap.max_width = 幅,
            egui::TextWrapMode::Truncate => {
                組み方.wrap.max_width = 幅;
                組み方.wrap.max_rows = 1;
                組み方.wrap.break_anywhere = true;
            }
            egui::TextWrapMode::Extend => 組み方.wrap.max_width = f32::INFINITY,
        }
        組み方
    }
}
