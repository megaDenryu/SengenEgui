//! パネルの並べ方の保存の形。書くときは並べ方をそのまま書き、読むときはこの形で受け取ってから並べ方の決まりを確かめる。
//! serde の導出に任せると、同じパネルを2か所に置いた並べ方や、重なった番号のウインドウをそのまま受け取ってしまうためである。
//! 枠のタブの数と前のタブの番号は枠の保存の形が、ウインドウの番号はメインでないウインドウListの保存の形が確かめる。

use super::error::並べ方の生成Error;
use super::layout::パネルの並べ方;
use super::other_window::メインでないウインドウ;
use super::other_window_list::メインでないウインドウList;
use super::tree::枠の木;
use super::ウインドウの識別子def::ウインドウの番号;

/// 並べ方の保存の形とは、保存したパネルの並べ方を読むときに、並べ方の決まりを確かめる前に受け取る形のことである。
#[derive(serde::Deserialize)]
pub(super) struct 並べ方の保存の形<P> {
    メインのウインドウ: Option<枠の木<P>>,
    メインでないウインドウ: メインでないウインドウList<P>,
}

impl<P: PartialEq> TryFrom<並べ方の保存の形<P>> for パネルの並べ方<P> {
    type Error = 並べ方の生成Error;

    fn try_from(形: 並べ方の保存の形<P>) -> Result<Self, Self::Error> {
        let 並べ方 = Self {
            メインのウインドウ: 形.メインのウインドウ,
            メインでないウインドウ: 形.メインでないウインドウ,
        };
        並べ方.check重なりが無い()?;
        Ok(並べ方)
    }
}

/// ウインドウListの保存の形とは、保存したメインでないウインドウListを読むときに、番号の決まりを確かめる前に受け取る形のことである。
#[derive(serde::Deserialize)]
pub(super) struct ウインドウListの保存の形<P> {
    並び: Vec<メインでないウインドウ<P>>,
    次の番号: ウインドウの番号,
}

impl<P> TryFrom<ウインドウListの保存の形<P>> for メインでないウインドウList<P> {
    type Error = 並べ方の生成Error;

    fn try_from(形: ウインドウListの保存の形<P>) -> Result<Self, Self::Error> {
        Self::try_from並びと次の番号(形.並び, 形.次の番号)
    }
}
