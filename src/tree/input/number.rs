//! 数値入力。ドラッグと直接入力で数を変える。数の型は egui の `Numeric` を満たす型で汎用である。
//! ノードへ変換する時点で数の型を閉包へ閉じ込める（`erased` 参照）。

use std::ops::RangeInclusive;
use std::rc::Rc;

use crate::style::スタイル;
use crate::tree::input::erased::型を消した入力型;
use crate::tree::input::入力の部品;
use crate::tree::input::数の部品の応答def::数の部品の応答;
use crate::tree::ノード;
use crate::tree::読み上げの名前def::読み上げの名前;

#[path = "number/大きさを見積もる.rs"]
mod 大きさを見積もる;
#[path = "number/打ちかけの枠.rs"]
mod 打ちかけの枠;
#[path = "number/描く.rs"]
mod 描く;

/// 数値入力型とは、範囲内の数をドラッグと直接入力で編集する部品の記述のことである。
/// 直接入力で何も打たずに欄を離れたときは、欄が丸めて出していた字を値にせず、何も発しない。
pub struct 数値入力型<M, 数: egui::emath::Numeric> {
    値: 数,
    範囲: RangeInclusive<数>,
    応答の指定: 数の部品の応答<M, 数>,
    刻み指定: Option<数>,
    前置き指定: Option<String>,
    後置き指定: Option<String>,
    小数点以下の桁数指定: Option<usize>,
    読み上げの名前指定: Option<読み上げの名前>,
    打ちかけの装飾: Option<スタイル>,
}

impl<M, 数: egui::emath::Numeric> 数値入力型<M, 数> {
    pub(crate) fn 新規(
        値: 数,
        範囲: RangeInclusive<数>,
        新しい値から応答を作る: Box<dyn Fn(数) -> M>,
    ) -> Self {
        Self {
            値,
            範囲,
            応答の指定: 数の部品の応答::from値が変わったときの指定(
                新しい値から応答を作る,
            ),
            刻み指定: None,
            前置き指定: None,
            後置き指定: None,
            小数点以下の桁数指定: None,
            読み上げの名前指定: None,
            打ちかけの装飾: None,
        }
    }

    /// 1論理画素のドラッグで変わる量を指定する。
    pub fn 刻み(mut self, 刻み: 数) -> Self {
        self.刻み指定 = Some(刻み);
        self
    }

    /// 数の前に添える文字を指定する。
    pub fn 前置き(mut self, 文字: impl Into<String>) -> Self {
        self.前置き指定 = Some(文字.into());
        self
    }

    /// 数の後に添える文字（単位等）を指定する。
    pub fn 後置き(mut self, 文字: impl Into<String>) -> Self {
        self.後置き指定 = Some(文字.into());
        self
    }

    /// 小数点以下を常にこの桁数で表示する。秒を 1.50 のように揃えて見せるときに使う。
    pub fn 小数点以下の桁数(mut self, 桁数: usize) -> Self {
        self.小数点以下の桁数指定 = Some(桁数);
        self
    }

    /// 操作を終えたとき（ドラッグを放したとき、またはドラッグ以外の操作で値が変わったとき）に、その時点の値から作った応答を発する。
    /// ドラッグ以外の操作とは、直接入力の確定（Enter かフォーカスが外れたとき）と、フォーカスを持つ間の矢印キーである。
    /// この指定があると、直接入力は打鍵のたびでなく確定したときだけ値を変える。値が変わるたびの応答も今までどおり発し、
    /// 同じ回に両方が出るときは変わった応答が先に並ぶ。利用する側は、ドラッグの間の値の変化を1つの操作にまとめる区切りに使える。
    pub fn 操作を終えたら発する(
        mut self,
        値から応答を作る: impl Fn(数) -> M + 'static,
    ) -> Self {
        self.応答の指定.set操作を終えたとき(値から応答を作る);
        self
    }

    /// ドラッグを Escape で打ち切ったとき（取りやめたとき）に、ドラッグを始める前の値から作った応答を発する。
    /// 取りやめた描画では、値が変わった応答と操作を終えた応答を発しないので、利用する側は確定と取りやめを取り違えない。
    /// この指定が無い欄は、打ち切ったドラッグも、放したときと同じに操作を終えたものとして扱う。
    pub fn ドラッグを取りやめたら発する(
        mut self,
        始める前の値から応答を作る: impl Fn(数) -> M + 'static,
    ) -> Self {
        self.応答の指定
            .set取りやめたとき(始める前の値から応答を作る);
        self
    }

    /// `操作を終えたら発する` を指定した欄で、直接入力で数を打ち、まだ確定していない間（打ちかけの間）だけ、指定した装飾の枠線を欄の周りに描く。
    /// その指定が無い欄は打鍵のたびに値が入るので、打ちかけの間が無く、何も描かない。
    /// 枠線は、欄の矩形を装飾の内余白の分だけ外へ広げた矩形に描き、場所を取らないので、欄の大きさと並びは変わらない。
    /// 使う項目は内余白（線を引く位置）・枠線色・枠線太さ・枠線の線種・角丸・辺の枠線である。
    pub fn 打ちかけの間の装飾(mut self, 指定: スタイル) -> Self {
        self.打ちかけの装飾 = Some(指定);
        self
    }

    /// 画面の読み上げの道具が、この欄を呼ぶ名前を指定する。数値入力は、指定しなければ値だけを出し、名前を出さない。
    pub fn 読み上げの名前(mut self, 名前: impl Into<String>) -> Self {
        self.読み上げの名前指定 = Some(読み上げの名前::新規(名前));
        self
    }
}

impl<M: 'static, 数: egui::emath::Numeric> From<数値入力型<M, 数>> for 入力の部品<M> {
    fn from(値: 数値入力型<M, 数>) -> Self {
        let 値 = Rc::new(値);
        let 見積もる値 = Rc::clone(&値);
        let 消去済み = 型を消した入力型::新規(
            Box::new(move |ui| 値.描画する(ui)),
            Box::new(move |材料, 範囲| 見積もる値.大きさを見積もる(材料, 範囲)),
        );
        Self::数値入力(消去済み)
    }
}

impl<M: 'static, 数: egui::emath::Numeric> From<数値入力型<M, 数>> for ノード<M> {
    fn from(値: 数値入力型<M, 数>) -> Self {
        Self::入力(入力の部品::from(値))
    }
}
