//! @purpose 同じ場所の部品が映す物が替わったときに、引いている途中・押している途中・焦点・打ちかけを、替わった後の部品へ続けないために、範囲の中の部品の egui の識別子へ混ぜる鍵。
//! @external egui 0.32.3 の `Ui` は、置いた順の番号から作る自動の識別子(`next_auto_id`)と、名前から作る識別子(`make_persistent_id`)を別に作る。スクロールの位置と折り畳みの開き閉じは名前から作る側で覚える。
//! @contract 鍵は、範囲の中の自動の識別子の番号をずらす。名前から識別子を作る部品のうち、操作の途中を覚える物は、自分の識別子を `識別子へ混ぜる` に通す。スクロールの位置などを覚える容器は通さない。

/// @proof 操作の途中を分ける鍵とは、`操作の途中を鍵で分ける` で包んだ範囲を描くあいだ、その範囲の部品の識別子へ混ぜる値のことである。
/// @contract egui の本体につき1つだけ当たる。入れ子にすると、内側の範囲では、外の鍵と内の鍵を合わせた鍵が当たる。
#[derive(Clone, Copy)]
pub(crate) struct 操作の途中を分ける鍵(egui::Id);

impl 操作の途中を分ける鍵 {
    fn 記憶の識別子() -> egui::Id {
        egui::Id::new("SengenEgui の操作の途中を分ける鍵")
    }

    fn find適用中(eguiの本体: &egui::Context) -> Option<Self> {
        eguiの本体.data(|記憶域| 記憶域.get_temp::<Self>(Self::記憶の識別子()))
    }

    fn set適用中(eguiの本体: &egui::Context, 鍵: Option<Self>) {
        eguiの本体.data_mut(|記憶域| match 鍵 {
            Some(鍵) => 記憶域.insert_temp(Self::記憶の識別子(), 鍵),
            None => 記憶域.remove::<Self>(Self::記憶の識別子()),
        });
    }

    /// @contract 鍵が当たっていなければ、渡した識別子のままである。
    pub(crate) fn 識別子へ混ぜる(
        eguiの本体: &egui::Context,
        識別子: egui::Id,
    ) -> egui::Id {
        Self::find適用中(eguiの本体).map_or(識別子, |鍵| 識別子.with(鍵.0))
    }

    /// @contract 描いた後の `ui` の自動の識別子は、鍵の値によらず同じ番号から続く。範囲の後に置く部品を、鍵で替えないためである。
    pub(crate) fn 当てて描く<描いた結果>(
        ui: &mut egui::Ui,
        鍵: &str,
        描く: impl FnOnce(&mut egui::Ui) -> 描いた結果,
    ) -> 描いた結果 {
        let 鍵 = match Self::find適用中(ui.ctx()) {
            Some(外の鍵) => Self(外の鍵.0.with(鍵)),
            None => Self(egui::Id::new(鍵)),
        };
        let _戻す守り = 鍵の一時切り替え::from本体と当てる鍵(ui.ctx(), 鍵);
        鍵.自動の識別子をずらして描く(ui, 描く)
    }

    /// @external egui の浮かぶ物(`Area`)の中身の `Ui` は、浮かぶ物の識別子から作られ、浮かぶ物を置いた `ui` のずらした番号を受け継がない。
    /// @contract 浮かぶ物の識別子には鍵を混ぜないので、浮かぶ物の位置と大きさの覚えは鍵で替わらない。
    pub(crate) fn 浮かぶ物の中身を描く<描いた結果>(
        内側: &mut egui::Ui,
        描く: impl FnOnce(&mut egui::Ui) -> 描いた結果,
    ) -> 描いた結果 {
        match Self::find適用中(内側.ctx()) {
            Some(鍵) => 鍵.自動の識別子をずらして描く(内側, 描く),
            None => 描く(内側),
        }
    }

    // @rejected 鍵を識別子にした子の `Ui` の中へ描く形(`push_id`)は採らない。名前から作る識別子も替わるので、スクロールの位置と折り畳みの開き閉じが鍵ごとになり、子の `Ui` を挟む分だけ配置も変わりうる。
    fn 自動の識別子をずらして描く<描いた結果>(
        self,
        ui: &mut egui::Ui,
        描く: impl FnOnce(&mut egui::Ui) -> 描いた結果,
    ) -> 描いた結果 {
        let ずらす量 = self.calcずらす量();
        ui.skip_ahead_auto_ids(ずらす量);
        let 結果 = 描く(ui);
        ui.skip_ahead_auto_ids(ずらす量.wrapping_neg());
        結果
    }

    // @external `skip_ahead_auto_ids` は `usize` で受けるので、64ビットの識別子の値から `usize` の幅の分を取る。
    fn calcずらす量(self) -> usize {
        let 値 = self.0.value().to_ne_bytes();
        let mut 幅の分 = [0; size_of::<usize>()];
        幅の分.copy_from_slice(&値[..size_of::<usize>()]);
        usize::from_ne_bytes(幅の分)
    }
}

/// @contract 値を持つあいだだけ鍵が当たり、捨てると元の鍵へ戻る。子の描画が途中で抜けても元へ戻る。
#[must_use = "捨てると、鍵がすぐ元へ戻る"]
struct 鍵の一時切り替え {
    eguiの本体: egui::Context,
    元の鍵: Option<操作の途中を分ける鍵>,
}

impl 鍵の一時切り替え {
    fn from本体と当てる鍵(
        eguiの本体: &egui::Context, 鍵: 操作の途中を分ける鍵
    ) -> Self {
        let 元の鍵 = 操作の途中を分ける鍵::find適用中(eguiの本体);
        操作の途中を分ける鍵::set適用中(eguiの本体, Some(鍵));
        Self {
            eguiの本体: eguiの本体.clone(),
            元の鍵,
        }
    }
}

impl Drop for 鍵の一時切り替え {
    fn drop(&mut self) {
        操作の途中を分ける鍵::set適用中(&self.eguiの本体, self.元の鍵);
    }
}
