//! 複数行テキスト入力。現在値はこのフレームの値を渡し、変更は新しい値から応答を作って発行する。
//! 発行の様式（毎キー・確定時のみ）は `text_common` が担う。

use std::rc::Rc;

use crate::measure::{大きさの見積もり, 置ける範囲, 論理画素};
use crate::style::スタイル;
use crate::tree::input::text_common::{テキスト入力の共通, 欄の組み方};
use crate::tree::大きさを見積もる材料;

/// 複数行テキスト入力型とは、複数行の文字列を編集する部品の記述のことである。
pub struct 複数行テキスト入力型<M> {
    共通: テキスト入力の共通<M>,
    行数指定: Option<usize>,
    等幅指定: bool,
}

impl<M> 複数行テキスト入力型<M> {
    pub(crate) fn 新規(
        値: String, 新しい値から応答を作る: Box<dyn Fn(String) -> M>
    ) -> Self {
        Self {
            共通: テキスト入力の共通::新規(値, 新しい値から応答を作る),
            行数指定: None,
            等幅指定: false,
        }
    }

    /// 最初に見せる行数を指定する。内容がこれより長ければ欄が伸びる。
    pub fn 行数(mut self, 行数: usize) -> Self {
        self.行数指定 = Some(行数);
        self
    }

    /// 等幅の書体で表示する。コードや表の編集に使う。
    pub fn 等幅(mut self) -> Self {
        self.等幅指定 = true;
        self
    }

    /// 入力欄の幅を指定する。幅は枠の内側の幅である。`幅いっぱい` とは後に書いた方が効く。
    pub fn 幅(mut self, 幅: 論理画素) -> Self {
        self.共通.幅を指定する(幅);
        self
    }

    /// 入力欄を使える幅いっぱいに広げる。横並びの中では、並びの残りの幅いっぱいになる。
    pub fn 幅いっぱい(mut self) -> Self {
        self.共通.使える幅いっぱいにする();
        self
    }

    /// 入力欄の幅の下限を指定する。下限は枠の内側の幅であり、使える幅が下限より狭ければはみ出して描く。
    pub fn 最小幅(mut self, 下限: 論理画素) -> Self {
        self.共通.幅の下限を指定する(下限);
        self
    }

    /// 装飾を適用する。使う項目は文字色（入力した文字の色）と背景色（欄の地の色）である。
    /// 背景色を指定しなければ、欄の地はテーマの入力欄の面の色（未指定ならテーマが導いた窪んだ色）になる。
    pub fn 装飾(mut self, 指定: スタイル) -> Self {
        self.共通.装飾を指定する(指定);
        self
    }

    /// 画面の読み上げの道具が、この欄を呼ぶ名前を指定する。指定しなければ案内文が名前になる。
    pub fn 読み上げの名前(mut self, 名前: impl Into<String>) -> Self {
        self.共通.読み上げの名前を指定する(名前.into());
        self
    }

    /// 未入力のときに淡色で表示する案内文を設定する。
    pub fn 案内文(mut self, 案内: impl Into<String>) -> Self {
        self.共通.案内文を指定する(案内.into());
        self
    }

    /// 毎キーでなく、フォーカスが外れたときだけ発行する。
    /// 識別子は下書きの置き場の識別子で、同一画面内で重複させない。
    pub fn 確定時のみ発行(mut self, 識別子: impl Into<String>) -> Self {
        self.共通.確定時識別子を指定する(識別子.into());
        self
    }

    pub(crate) fn 描画する(
        &self,
        ui: &mut egui::Ui,
        発行した応答: &mut Vec<M>,
    ) -> egui::Response
    where
        M: Clone,
    {
        let 欄 = 欄の組み方::from複数行の指定(self.行数指定, self.等幅指定);
        self.共通.描画する(ui, 発行した応答, 欄)
    }

    /// 欄の枠を含めた大きさを、描く前に見積もる。文字の行が行数より多ければ、欄は文字の行に合わせて伸びる。
    pub(crate) fn 大きさを見積もる(
        &self,
        材料: &大きさを見積もる材料,
        範囲: 置ける範囲,
    ) -> 大きさの見積もり {
        let 欄 = 欄の組み方::from複数行の指定(self.行数指定, self.等幅指定);
        self.共通.大きさを見積もる(材料, 範囲, 欄)
    }
}

impl<M: 'static> 複数行テキスト入力型<M> {
    pub(crate) fn 写す<N: 'static>(
        self,
        応答を変換する: Rc<dyn Fn(M) -> N>,
    ) -> 複数行テキスト入力型<N> {
        複数行テキスト入力型 {
            共通: self.共通.写す(応答を変換する),
            行数指定: self.行数指定,
            等幅指定: self.等幅指定,
        }
    }
}
