//! 前のアイコンを持てる文字つきボタン(ボタンと選択ボタン)が共有する、前のアイコンの扱い。
//! 担当は、文字と前のアイコンと説明の組から、egui のボタンの土台と、ホバーで出す説明と、アイコンを描けなかった理由を作ることである。
//! 面の塗り・枠・最小幅・選ばれているかは、呼び出す側(ボタンの部品を組む・選択ボタンの部品を組む)が土台へ重ねる。

use super::前のアイコンの描画error::前のアイコンの描画Error;
use crate::icon::アイコン;
use crate::style::スタイル;
use crate::tree::display::icon::{一辺の大きさ, 画像を組む};
use crate::部品の描き手の差し替え::部品の種類;

/// 前のアイコン付きの文字とは、ボタンか選択ボタンが持つ、表示文字列と前のアイコンと説明の組のことである。借りた値だけを持つ。
/// 説明は、文字を持たないアイコンだけの部品が必ず持つ。文字を持つ部品は持たない。
pub(super) struct 前のアイコン付きの文字<'a> {
    pub(super) 表示文字列: &'a str,
    pub(super) 前のアイコン: Option<アイコン>,
    pub(super) 説明: Option<&'a str>,
}

impl<'a> 前のアイコン付きの文字<'a> {
    /// 文字を持たず、前のアイコンだけを持つか。
    fn アイコンだけか(&self) -> bool {
        self.表示文字列.is_empty() && self.前のアイコン.is_some()
    }

    /// 文字も説明も持たず、前のアイコンだけを付けたか。説明を持たない押せるアイコンになるため、アイコンを描かず、失敗の印の「?」を置く。
    fn 説明の無いアイコンだけか(&self) -> bool {
        self.アイコンだけか() && self.説明.is_none()
    }

    /// 描き手へ渡す種類。文字を持たず、アイコンと説明を持つ部品はアイコンのボタン、それ以外はボタンである。
    pub(super) fn 描き手へ渡す種類(&self) -> 部品の種類<'static> {
        if self.アイコンだけか() && self.説明.is_some() {
            部品の種類::アイコンのボタン
        } else {
            部品の種類::ボタン
        }
    }

    /// 大きさを見積もるときに置く文字。文字も説明も無いアイコンだけの部品は、アイコンを描かず「?」だけを置くので、「?」を返す。
    pub(super) fn 見積もりの文字(&self) -> &'a str {
        if self.説明の無いアイコンだけか() {
            "?"
        } else {
            self.表示文字列
        }
    }

    /// 大きさを見積もるときに置くアイコン。文字も説明も無いアイコンだけの部品は、アイコンを描かないので、無しを返す。
    pub(super) fn 見積もりのアイコン(&self) -> Option<アイコン> {
        self.前のアイコン.filter(|_| !self.説明の無いアイコンだけか())
    }

    /// 説明を、ポインタが乗ったときに出す。egui の `on_hover_text`(押せるときだけ出る)と `on_disabled_hover_text`(押せないときだけ出る)を両方呼ぶので、
    /// どちらの状態でも読める。説明を持たない部品(文字つきの部品)には何もしない。
    pub(super) fn 説明を付ける(&self, 反応: egui::Response) -> egui::Response {
        match self.説明 {
            Some(文) => 反応
                .on_hover_text(文.to_string())
                .on_disabled_hover_text(文.to_string()),
            None => 反応,
        }
    }

    /// 文字とアイコンを組んだ egui のボタンの土台と、前のアイコンを描けなかった理由を返す。
    /// 文字は、文字列から装飾まで当てた文字を返す関数(`文字を作る`)で作る。
    /// 文字色は、文字とアイコンを固定の色で塗る指定である。無ければ、アイコンの色は、状態に応じた文字の色に従う。
    /// アイコンを描けず文字も空の部品は、押す場所が見えなくならないよう失敗の印の「?」を出す。
    pub(super) fn 土台を組む(
        &self,
        ui: &egui::Ui,
        装飾: &スタイル,
        文字色: Option<egui::Color32>,
        文字を作る: &dyn Fn(&str) -> egui::RichText,
    ) -> (egui::Button<'static>, Option<前のアイコンの描画Error>) {
        let Some(アイコン) = self.前のアイコン else {
            return (egui::Button::new(文字を作る(self.表示文字列)), None);
        };
        let (画像, 描けなかった理由) = self.前のアイコンを描く(ui, &アイコン, 装飾, 文字色);
        let 置く文字 = (!self.表示文字列.is_empty() || 画像.is_none()).then(|| {
            if self.表示文字列.is_empty() {
                文字を作る("?").into()
            } else {
                文字を作る(self.表示文字列).into()
            }
        });
        let 土台 = egui::Button::opt_image_and_text(画像, 置く文字)
            .image_tint_follows_text_color(文字色.is_none());
        (土台, 描けなかった理由)
    }

    /// 前のアイコンを描いた画像を返す。描けなかったときと、文字も説明も無い部品のアイコンは、画像を作らず理由を返す。
    fn 前のアイコンを描く(
        &self,
        ui: &egui::Ui,
        アイコン: &アイコン,
        装飾: &スタイル,
        文字色: Option<egui::Color32>,
    ) -> (
        Option<egui::Image<'static>>,
        Option<前のアイコンの描画Error>,
    ) {
        if self.説明の無いアイコンだけか() {
            return (
                None,
                Some(前のアイコンの描画Error::説明の無いアイコンだけのボタン),
            );
        }
        let 大きさ = 一辺の大きさ(ui, 装飾);
        match アイコン.テクスチャを得る(ui.ctx(), 大きさ) {
            Ok(参照) => {
                let 画像 = 画像を組む(参照.into(), 大きさ);
                let 画像 = match 文字色 {
                    Some(色) => 画像.tint(色),
                    None => 画像,
                };
                (Some(画像), None)
            }
            Err(不正) => (
                None,
                Some(前のアイコンの描画Error::アイコンを描けない(不正)),
            ),
        }
    }
}
