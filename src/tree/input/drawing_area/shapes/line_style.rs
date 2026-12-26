//! 線の描き方。図形の線（折れ線・多角形と円の縁）を引く太さと色と、破線にするかである。
//! 太さと破線の刻みは欄の論理画素で測り、視点の拡大縮小で変えない。拡大しても線が太らず、画面の上で同じ太さに見えるためである。

use crate::measure::論理画素;

/// 破線の刻みとは、破線の引く部分の長さと空ける部分の長さの組のことである。どちらも欄の論理画素で測る。
#[derive(Clone, Copy, Debug, PartialEq)]
struct 破線の刻み {
    引く長さ: 論理画素,
    空ける長さ: 論理画素,
}

/// 線の描き方とは、図形の線を引く太さと色と、実線か破線かの組のことである。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct 線の描き方 {
    太さ: 論理画素,
    色: egui::Color32,
    破線: Option<破線の刻み>,
}

impl 線の描き方 {
    /// 太さ（欄の論理画素）と色で引く実線の描き方を作る。
    pub const fn 生成する(太さ: 論理画素, 色: egui::Color32) -> Self {
        Self {
            太さ,
            色,
            破線: None,
        }
    }

    /// 破線にした描き方を返す。引く部分の長さと空ける部分の長さを、この順に欄の論理画素で渡す。
    pub const fn 破線にする(
        self, 引く長さ: 論理画素, 空ける長さ: 論理画素
    ) -> Self {
        Self {
            破線: Some(破線の刻み {
                引く長さ,
                空ける長さ,
            }),
            ..self
        }
    }

    pub(super) const fn 破線か(self) -> bool {
        self.破線.is_some()
    }

    pub(super) fn eguiの線(self) -> egui::Stroke {
        egui::Stroke::new(self.太さ.eguiへ渡す値(), self.色)
    }

    /// 画面の位置の並びを、この描き方で結ぶ図形を足す。閉じるなら最後の位置から最初の位置へも結ぶ。
    pub(super) fn 位置を結ぶ(
        self,
        位置の並び: Vec<egui::Pos2>,
        閉じる: bool,
        足す先: &mut Vec<egui::Shape>,
    ) {
        if 位置の並び.len() < 2 {
            return;
        }
        match self.破線 {
            None if 閉じる => 足す先.push(egui::Shape::closed_line(位置の並び, self.eguiの線())),
            None => 足す先.push(egui::Shape::line(位置の並び, self.eguiの線())),
            Some(刻み) => {
                let mut 並び = 位置の並び;
                if 閉じる && let Some(最初) = 並び.first().copied() {
                    並び.push(最初);
                }
                足す先.extend(egui::Shape::dashed_line(
                    &並び,
                    self.eguiの線(),
                    刻み.引く長さ.eguiへ渡す値(),
                    刻み.空ける長さ.eguiへ渡す値(),
                ));
            }
        }
    }
}
