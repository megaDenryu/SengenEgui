//! 進捗バー。割合を横棒で示す。割合の値はこのフレームの値を渡す。

use crate::measure::{
    割合, 大きさの見積もり, 置ける範囲, 縦横の論理画素, 論理画素, 長さの上限,
};
use crate::tree::大きさを見積もる材料;

/// 幅を指定せず利用できる幅に広げるときの、egui が保つ棒の最小の幅。
const 棒の最小の幅: 論理画素 = 論理画素::生成する(96.0);

/// 進捗バー型とは、割合を横棒で示す部品の記述のことである。
pub struct 進捗バー型 {
    割合: 割合,
    添える文字: Option<String>,
    割合を表示する指定: bool,
    幅指定: Option<論理画素>,
}

impl 進捗バー型 {
    pub(crate) fn 新規(割合: 割合) -> Self {
        Self {
            割合,
            添える文字: None,
            割合を表示する指定: false,
            幅指定: None,
        }
    }

    /// 棒の上に重ねて表示する文字を添える。
    pub fn 文字を添える(mut self, 文字: impl Into<String>) -> Self {
        self.添える文字 = Some(文字.into());
        self
    }

    /// 棒の上に百分率の数値を重ねて表示する。
    pub fn 割合を表示する(mut self) -> Self {
        self.割合を表示する指定 = true;
        self
    }

    /// 棒の幅を指定する。未指定なら利用できる幅いっぱいに広げる。
    pub fn 幅(mut self, 幅: 論理画素) -> Self {
        self.幅指定 = Some(幅);
        self
    }

    // 大きさの見積もり。幅は、指定があればその幅、無ければ置ける範囲の幅(最小の幅を下回らない)に広がり、上限が無ければ最小の幅である。高さは押せる部品の最小の高さである。
    pub(crate) fn 大きさを見積もる(
        &self,
        材料: &大きさを見積もる材料,
        範囲: 置ける範囲,
    ) -> 大きさの見積もり {
        let 幅 = match (self.幅指定, 範囲.幅) {
            (Some(指定), _) => 指定,
            (None, 長さの上限::上限(長さ)) => 長さ.大きい方(棒の最小の幅),
            (None, 長さの上限::上限無し) => 棒の最小の幅,
        };
        大きさの見積もり::大きさ(縦横の論理画素::生成する(
            幅,
            材料.押せる部品の最小の高さ(),
        ))
    }

    pub(crate) fn 描画する(&self, ui: &mut egui::Ui) -> egui::Response {
        let mut 部品 = egui::ProgressBar::new(self.割合.eguiへ渡す値());
        if let Some(文字) = &self.添える文字 {
            部品 = 部品.text(文字.clone());
        }
        if self.割合を表示する指定 {
            部品 = 部品.show_percentage();
        }
        if let Some(幅) = self.幅指定 {
            部品 = 部品.desired_width(幅.eguiへ渡す値());
        }
        ui.add(部品)
    }
}
