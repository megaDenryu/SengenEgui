//! 区画の測り方List。パネルの中身のような区画を描くあいだ、その中で部品が使った矩形を集める。
//!
//! egui の `Ui::min_rect` は、`Ui::new_child` で作った子の Ui（中央パネル・縁のパネル・重ねる子）の場所を親へ足さない。
//! そのため、区画の Ui の `min_rect` を読むと、中央パネルや重ねた子の中の部品が数えられない。
//! ここでは、ノードを描くたびに、そのノードが使った矩形を、今測っている区画へ足す（`ノード::描画する`）。
//! 足すのは、部品と、子の大きさに合わせて大きさが決まる容器（積み・折り畳み見出し・格子など）の矩形である。
//! 渡された場所を全部占める容器（パネル・スクロール・使える大きさから組む・割合の矩形へ置く・パネルを並べる・重ね）は、
//! 自分の矩形を足さず、中の子の矩形だけが足される。
//! 浮きウィンドウ・メニュー・ツールチップのように別の重なりの層へ描く部品は、測っている区画と層が違うので足さない。
//! 重ねる容器の下地のように、場所を占めるためだけに置いた部品は、`数えずに描く` の中で描くと足さない。
//! 測り方は egui の一時記憶に、描く順に積んだ List で置く。区画の中に区画があれば、内側の部品は外側の区画にも足す。

/// 区画の測り方Listとは、今描いている区画の測り方を、外側から描く順に積んだもののことである。描き終えた区画の測り方は外す。
#[derive(Clone, Default)]
pub(crate) struct 区画の測り方List {
    測り方list: Vec<区画の測り方>,
}

/// 区画の測り方とは、部品が使った矩形を足していく区画か、足さずに描いている区画かの区別のことである。
#[derive(Clone, Copy)]
enum 区画の測り方 {
    測る {
        ビューポート: egui::ViewportId,
        層: egui::LayerId,
        使った矩形: Option<egui::Rect>,
    },
    数えない,
}

impl 区画の測り方List {
    fn 記憶の識別子() -> egui::Id {
        egui::Id::new("SengenEgui の区画の測り方List")
    }

    /// 描く手順の中で部品が使った矩形を、`ui` の切り抜きの内側で集めて返す。何も使わなければ `None` を返す。
    /// 数えるのは、`ui` と同じビューポートの同じ重なりの層に描いたノードだけである。
    pub(crate) fn 測りながら描く(
        ui: &mut egui::Ui,
        描く: impl FnOnce(&mut egui::Ui),
    ) -> Option<egui::Rect> {
        let 測り方 = 区画の測り方::測る {
            ビューポート: ui.ctx().viewport_id(),
            層: ui.layer_id(),
            使った矩形: None,
        };
        Self::積む(ui.ctx(), 測り方);
        描く(ui);
        match Self::外す(ui.ctx()) {
            Some(区画の測り方::測る {
                使った矩形, ..
            }) => 使った矩形,
            Some(区画の測り方::数えない) | None => None,
        }
    }

    /// 描く手順の中のノードを、外側で測っている区画へ足さずに描く。場所を占めるためだけに置く下地に使う。
    pub(crate) fn 数えずに描く<R>(
        ui: &mut egui::Ui,
        描く: impl FnOnce(&mut egui::Ui) -> R,
    ) -> R {
        Self::積む(ui.ctx(), 区画の測り方::数えない);
        let 結果 = 描く(ui);
        Self::外す(ui.ctx());
        結果
    }

    /// ノードが使った矩形を、`ui` の切り抜きで切り、測っている区画へ足す。数えない区画より外側へは足さない。
    /// 見えない Ui（重ねる子を初めて出す回の採寸など）と、面積の無い矩形は足さない。
    pub(crate) fn 使った矩形を足す(ui: &egui::Ui, 矩形: egui::Rect) {
        let 見えている矩形 = 矩形.intersect(ui.clip_rect());
        if !ui.is_visible() || !見えている矩形.is_positive() {
            return;
        }
        let (今のビューポート, 今の層) = (ui.ctx().viewport_id(), ui.layer_id());
        ui.ctx().data_mut(|記憶| {
            let 測り方list = &mut 記憶
                .get_temp_mut_or_default::<Self>(Self::記憶の識別子())
                .測り方list;
            for 測り方 in 測り方list.iter_mut().rev() {
                match 測り方 {
                    区画の測り方::数えない => return,
                    区画の測り方::測る {
                        ビューポート,
                        層,
                        使った矩形,
                    } if *ビューポート == 今のビューポート && *層 == 今の層 => {
                        *使った矩形 = Some(
                            使った矩形.map_or(見えている矩形, |前| 前.union(見えている矩形)),
                        );
                    }
                    区画の測り方::測る { .. } => {}
                }
            }
        });
    }

    fn 積む(本体: &egui::Context, 測り方: 区画の測り方) {
        本体.data_mut(|記憶| {
            記憶
                .get_temp_mut_or_default::<Self>(Self::記憶の識別子())
                .測り方list
                .push(測り方);
        });
    }

    fn 外す(本体: &egui::Context) -> Option<区画の測り方> {
        本体.data_mut(|記憶| {
            記憶
                .get_temp_mut_or_default::<Self>(Self::記憶の識別子())
                .測り方list
                .pop()
        })
    }
}
