//! チェックボックスの記述と描画。現在値はこのフレームの値を渡し、変更は新しい値から応答を作って発行する。

use std::rc::Rc;

use crate::style::スタイル;
use crate::tree::読み上げの名前def::読み上げの名前;
use crate::部品の描き手の差し替え::{
    取った場所, 指定された面, 見た目を変えて描く, 部品の状態, 部品の種類, 部品の面を消す,
};

/// チェックボックス型とは、真偽の値を切り替える部品の記述のことである。
pub struct チェックボックス型<M> {
    表示文字列: String,
    値: bool,
    新しい値から応答を作る: Box<dyn Fn(bool) -> M>,
    装飾値: スタイル,
    読み上げの名前指定: Option<読み上げの名前>,
}

impl<M> チェックボックス型<M> {
    pub(crate) fn 新規(
        表示文字列: String,
        値: bool,
        新しい値から応答を作る: Box<dyn Fn(bool) -> M>,
    ) -> Self {
        Self {
            表示文字列,
            値,
            新しい値から応答を作る,
            装飾値: スタイル::無指定,
            読み上げの名前指定: None,
        }
    }

    /// 画面の読み上げの道具が、このチェックボックスを呼ぶ名前を指定する。表示の文字を持たない箱に付ける。指定しなければ表示の文字が名前になる。
    pub fn 読み上げの名前(mut self, 名前: impl Into<String>) -> Self {
        self.読み上げの名前指定 = Some(読み上げの名前::新規(名前));
        self
    }

    /// 装飾を適用する。装飾は名前付き定数として構造の外で定義する（lib.rs 方針3）。
    pub fn 装飾(mut self, 指定: スタイル) -> Self {
        self.装飾値 = 指定;
        self
    }

    /// チェックボックスを描く。部品の描き手が当たっていれば、egui の箱の地と枠を消して置き、描き手の図形を文字とチェックマークより先に描く。
    /// 描き手へは、文字を含まない箱の矩形を渡し、入っているを選ばれているとして状態に載せる。
    pub(crate) fn 描画する(
        &self,
        ui: &mut egui::Ui,
        発行した応答: &mut Vec<M>,
    ) -> egui::Response {
        let 場所 = 取った場所::取る(ui);
        let mut 値 = self.値;
        let 文字 = self
            .装飾値
            .文字へ適用する(egui::RichText::new(self.表示文字列.clone()));
        let 反応 = if 場所.任せるか() {
            見た目を変えて描く(ui, 部品の面を消す, |内側| {
                内側.checkbox(&mut 値, 文字)
            })
        } else {
            ui.checkbox(&mut 値, 文字)
        };
        if let Some(名前) = &self.読み上げの名前指定 {
            名前.チェックボックスへ付ける(&反応, 値);
        }
        場所.図形を入れる(
            部品の種類::チェックの箱,
            箱の矩形(ui, 反応.rect),
            部品の状態::from反応(&反応, 値),
            指定された面::スタイルから作る(&self.装飾値, ui.visuals()),
        );
        if 反応.changed() {
            発行した応答.push((self.新しい値から応答を作る)(値));
        }
        反応
    }
}

// 文字を含まないチェックの箱の矩形。egui は箱を、部品の矩形の左端から `spacing.icon_width` の正方形として縦の中央に置く。
// 注意: egui の版を上げるときは、egui のチェックボックスの箱の置き方が `Spacing::icon_rectangles` のままかを確かめる。
fn 箱の矩形(ui: &egui::Ui, 部品の矩形: egui::Rect) -> egui::Rect {
    ui.spacing().icon_rectangles(部品の矩形).1
}

impl<M: 'static> チェックボックス型<M> {
    /// 応答型を別の型へ写す。ノードの `写す` から呼ばれる。
    pub(crate) fn 写す<N: 'static>(
        self,
        応答を変換する: Rc<dyn Fn(M) -> N>,
    ) -> チェックボックス型<N> {
        let 元の変更 = self.新しい値から応答を作る;
        チェックボックス型 {
            表示文字列: self.表示文字列,
            値: self.値,
            新しい値から応答を作る: Box::new(move |値| {
                応答を変換する(元の変更(値))
            }),
            装飾値: self.装飾値,
            読み上げの名前指定: self.読み上げの名前指定,
        }
    }
}
