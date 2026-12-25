//! @contract 右クリックを受けて開いたメニューの数を、egui の一時記憶で数える。数は描画をまたいで増えるだけなので、子を描く前の数と後の数が違えば、子の内側の右クリックメニューが受けたと分かる。

/// @contract 内側のメニューは外側より先に描き終わって数を増やすので、外側は自分の判定の前に子の内側が受けたかを知れる。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct 受けた右クリックの数(u64);

impl 受けた右クリックの数 {
    pub(super) fn from一時記憶(eguiの本体: &egui::Context) -> Self {
        eguiの本体
            .data(|記憶域| 記憶域.get_temp::<Self>(Self::鍵()))
            .unwrap_or_default()
    }

    pub(super) fn 一件を数える(eguiの本体: &egui::Context) {
        let 次の数 = Self(Self::from一時記憶(eguiの本体).0.wrapping_add(1));
        eguiの本体.data_mut(|記憶域| 記憶域.insert_temp(Self::鍵(), 次の数));
    }

    fn 鍵() -> egui::Id {
        egui::Id::new("sengen_egui::受けた右クリックの数")
    }
}
