//! 落とし先の枠の描き方。運ばれている値の様子から、枠を描くかと、枠の塗りと線を決める。受け取れるかを問う閉包もここで作る。

use std::any::Any;
use std::rc::Rc;

/// 受け取るかの条件を、運ばれている値を見て受け取れるかを答える問いにする。型が違う値と、条件が偽の値は受け取れない。
pub(super) fn to受け取れる値が運ばれているかの問い<運ぶ値: Any + Send + Sync>(
    受け取るか: impl Fn(&運ぶ値) -> bool + 'static,
) -> Rc<dyn Fn(&egui::Context) -> bool> {
    Rc::new(move |eguiの本体| {
        egui::DragAndDrop::payload::<運ぶ値>(eguiの本体)
            .is_some_and(|値| 受け取るか(&値))
    })
}

/// 落とし先の枠の描き方とは、落とし先が枠を描く時機の区別のことである。
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum 落とし先の枠の描き方 {
    /// 何が運ばれていても枠を描く。
    常に描く,
    /// 受け取れる型の値が運ばれている間だけ枠を描く。
    運ばれている間だけ描く,
}

/// 運ばれている様子とは、ドラッグで運ばれている値が、この落とし先から見てどういうものかの区別のことである。
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum 運ばれている様子 {
    /// 何も運ばれていない。
    運ばれていない,
    /// 運ばれているが、この落とし先が受け取れない型か、受け取らないと答えた値である。
    受け取れない型が運ばれている,
    /// この落とし先が受け取れる値が運ばれている。
    受け取れる型が運ばれている,
}

impl 運ばれている様子 {
    pub(super) fn 調べる(eguiの本体: &egui::Context, 受け取れる型か: bool) -> Self {
        if !egui::DragAndDrop::has_any_payload(eguiの本体) {
            Self::運ばれていない
        } else if 受け取れる型か {
            Self::受け取れる型が運ばれている
        } else {
            Self::受け取れない型が運ばれている
        }
    }

    pub(super) fn 枠を描くか(self, 描き方: 落とし先の枠の描き方) -> bool {
        match 描き方 {
            落とし先の枠の描き方::常に描く => true,
            落とし先の枠の描き方::運ばれている間だけ描く => {
                self == Self::受け取れる型が運ばれている
            }
        }
    }

    /// 枠の塗りと線を決める。受け取れる型が運ばれていて指しているときは強調し、受け取れない型が運ばれているときは淡くする。
    pub(super) fn 枠の塗りと線(
        self,
        指しているか: bool,
        見た目: &egui::Visuals,
    ) -> (egui::Color32, egui::Stroke) {
        let 部品の見た目 = if self == Self::受け取れる型が運ばれている && 指しているか
        {
            見た目.widgets.active
        } else {
            見た目.widgets.inactive
        };
        let (塗り, mut 線) = (部品の見た目.bg_fill, 部品の見た目.bg_stroke);
        if self == Self::受け取れない型が運ばれている {
            線.color = 見た目.disable(線.color);
            return (見た目.disable(塗り), 線);
        }
        (塗り, 線)
    }
}
