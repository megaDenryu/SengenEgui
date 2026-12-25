//! @contract 題の行と固定する部品と中身の場所は、この型だけが決める。描く側は、この型が答えた矩形と線の位置のほかに座標を持たない。
//! @contract 縦の場所は全部、中身を描く前に決まる。題の行の高さは描く前に測る。固定する部品の高さは、中身より先にその部品を描いて受け取る。任意の部品は描かずには大きさが分からないことがあり、同じ回の中で先に描けば、遅れは出ない。
//! @contract 題の行の左右と境の線の左右は、描いた中身の幅を受け取って決まる。描かないと幅の分からない中身があるためである。
//! @rejected 描いた題名の大きさを次の回まで控えて、題名を描く幅の上限にする作り。初めの回に狭い幅で折り返した大きさが控えに残ると、次の回も同じ幅で折り返し、そこから戻らない。
//! @rejected 固定する部品の高さを次の回まで控える作り。開いた直後は控えが無いので中身の上限が1回遅れて決まり、枠が跳ねる。
//! @rejected 題の行の高さを空けた後に、同じ Ui の `set_max_height` で中身の上限を変える作り。egui は次に置く位置を、使った範囲の上端へ戻すので、空けた場所が無くなる。

use super::題の行の寸法def::題の行の寸法;

pub(super) struct モーダルの置き場所 {
    範囲: egui::Rect,
    題の行: Option<題の行の寸法>,
    部品の間: f32,
    中身の矩形: egui::Rect,
    固定した部品: Option<固定した部品の場所>,
}

// @contract 固定した部品の場所とは、固定する部品の上端の位置と、使った幅と、中身との境の線の縦の位置の組のことである。
#[derive(Clone, Copy)]
struct 固定した部品の場所 {
    上端: f32,
    幅: f32,
    境の線の位置: f32,
}

// @contract 題の行の矩形とは、題の行の全体の矩形と、その中で題名を置く矩形の組のことである。閉じるボタンは、行の右上の角にそろえて置く。
pub(super) struct 題の行の矩形 {
    pub(super) 行: egui::Rect,
    pub(super) 題名: egui::Rect,
}

impl モーダルの置き場所 {
    pub(super) fn from範囲と題の行と間(
        範囲: egui::Rect,
        題の行: Option<題の行の寸法>,
        部品の間: f32,
    ) -> Self {
        let 中身の上端 = 題の行.map_or(範囲.top(), |題の行| {
            範囲.top() + 題の行.高さ() + 部品の間
        });
        Self {
            範囲,
            題の行,
            部品の間,
            中身の矩形: Self::calc下の矩形(範囲, 中身の上端),
            固定した部品: None,
        }
    }

    /// @contract 固定する部品は、中身より先に、この矩形へ描く。
    pub(super) const fn 固定する部品を置ける矩形(&self) -> egui::Rect {
        self.中身の矩形
    }

    /// @contract 高さの無い部品は、指定しないときと同じ置き方にする。
    /// 固定する部品、間、境の線、間、中身の順に縦に並べる。間を両側に置くので、スクロールの切り取りが矩形の外へ出る分は、線を超えない。
    #[must_use]
    pub(super) fn with固定した部品(self, 描いた大きさ: egui::Vec2) -> Self {
        if 描いた大きさ.y <= 0.0 {
            return self;
        }
        let 境の線の位置 = self.中身の矩形.top() + 描いた大きさ.y + self.部品の間;
        Self {
            中身の矩形: Self::calc下の矩形(self.範囲, 境の線の位置 + self.部品の間),
            固定した部品: Some(固定した部品の場所 {
                上端: self.中身の矩形.top(),
                幅: 描いた大きさ.x.min(self.範囲.width()),
                境の線の位置,
            }),
            ..self
        }
    }

    pub(super) const fn 中身の矩形(&self) -> egui::Rect {
        self.中身の矩形
    }

    pub(super) fn 中身の最小の幅(&self) -> f32 {
        let 題の行の幅 = self.題の行.map_or(0.0, |題の行| 題の行.要る幅());
        let 固定した部品の幅 = self.固定した部品.map_or(0.0, |場所| 場所.幅);
        題の行の幅.max(固定した部品の幅)
    }

    /// @contract 固定する部品の上端から中身の上端までの縦の範囲である。固定する部品が無ければ None である。
    pub(super) fn calc固定した行の縦(&self) -> Option<egui::Rangef> {
        self.固定した部品
            .map(|場所| egui::Rangef::new(場所.上端, self.中身の矩形.top()))
    }

    /// @contract 固定する部品が無ければ None である。
    pub(super) fn calc境の線(&self, 描いた中身の幅: f32) -> Option<(egui::Rangef, f32)> {
        self.固定した部品.map(|場所| {
            let 横 = egui::Rangef::new(self.範囲.left(), self.範囲.left() + 描いた中身の幅);
            (横, 場所.境の線の位置)
        })
    }

    /// @contract 題の行が無ければ None である。
    pub(super) fn calc題の行の矩形(
        &self, 描いた中身の幅: f32
    ) -> Option<題の行の矩形> {
        self.題の行.map(|題の行| {
            let 行 =
                egui::Rect::from_min_size(self.範囲.min, egui::vec2(描いた中身の幅, 題の行.高さ()));
            題の行の矩形 {
                行,
                題名: 題の行.calc題名を置く矩形(行),
            }
        })
    }

    fn calc下の矩形(範囲: egui::Rect, 上端: f32) -> egui::Rect {
        egui::Rect::from_min_max(
            egui::pos2(範囲.left(), 上端),
            egui::pos2(範囲.right(), 範囲.bottom().max(上端)),
        )
    }
}
