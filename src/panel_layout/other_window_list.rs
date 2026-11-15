//! メインでないウインドウの並び。開いた順のウインドウと、次に開くウインドウへ配る番号を持つ。
//! 番号が重ならず、どの番号も次に配る番号より小さいという決まりを、この型だけが守る。ウインドウを開くのも閉じるのもこの型を通す。
//! パネルが無くなったウインドウは並びから除くため、並びのどのウインドウもパネルを1つ以上持つ。

use super::error::{並べ方の生成Error, 操作の適用Error};
use super::other_window::メインでないウインドウ;
use super::tree::枠の木;
use super::window::ウインドウの位置と大きさ;
use super::ウインドウの識別子def::{
    ウインドウの番号, ウインドウの識別子
};

/// メインでないウインドウListとは、メインでないウインドウを開いた順に並べたものと、次に開くウインドウへ配る番号の組のことである。
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(try_from = "super::persist::ウインドウListの保存の形<P>")]
pub(super) struct メインでないウインドウList<P> {
    並び: Vec<メインでないウインドウ<P>>,
    次の番号: ウインドウの番号,
}

impl<P> メインでないウインドウList<P> {
    /// 並びと次に配る番号から作る。番号が重なるか、まだ配っていない番号のウインドウがあれば理由を返す。
    pub(super) fn try_from並びと次の番号(
        並び: Vec<メインでないウインドウ<P>>,
        次の番号: ウインドウの番号,
    ) -> Result<Self, 並べ方の生成Error> {
        let 番号の並び: Vec<_> = 並び.iter().map(メインでないウインドウ::番号).collect();
        if 番号の並び.iter().any(|番号| *番号 >= 次の番号) {
            return Err(並べ方の生成Error::ウインドウの番号がまだ配られていない);
        }
        let 重なる = 番号の並び
            .iter()
            .enumerate()
            .any(|(位置, 番号)| 番号の並び[..位置].contains(番号));
        if 重なる {
            return Err(並べ方の生成Error::ウインドウの番号が重なる);
        }
        Ok(Self {
            並び, 次の番号
        })
    }

    pub(super) fn empty() -> Self {
        Self {
            並び: Vec::new(),
            次の番号: ウインドウの番号::最初,
        }
    }

    pub(super) fn 並び(&self) -> &[メインでないウインドウ<P>] {
        &self.並び
    }

    pub(super) fn iter識別子(&self) -> impl Iterator<Item = ウインドウの識別子> + '_ {
        self.並び
            .iter()
            .map(|ウインドウ| ウインドウの識別子::メインでない(ウインドウ.番号()))
    }

    pub(super) fn find(
        &self,
        番号: ウインドウの番号,
    ) -> Option<&メインでないウインドウ<P>> {
        self.並び
            .iter()
            .find(|ウインドウ| ウインドウ.番号() == 番号)
    }

    /// 木を持つウインドウを、まだ配っていない番号で開いた並び。
    pub(super) fn withウインドウを開く(
        mut self,
        木: 枠の木<P>,
        位置と大きさ: ウインドウの位置と大きさ,
    ) -> Self {
        self.並び.push(メインでないウインドウ::new(
            self.次の番号,
            位置と大きさ,
            木,
        ));
        self.次の番号 = self.次の番号.次の番号();
        self
    }

    /// すべてのウインドウの木を書き換えた並び。木が空になったウインドウは並びから除く。
    pub(super) fn with木を書き換える(
        self,
        mut 書き換え: impl FnMut(枠の木<P>) -> Option<枠の木<P>>,
    ) -> Self {
        Self {
            並び: self
                .並び
                .into_iter()
                .filter_map(|ウインドウ| {
                    ウインドウ.木を書き換えたウインドウ(&mut 書き換え)
                })
                .collect(),
            ..self
        }
    }

    /// 番号のウインドウだけを書き換えた並び。ウインドウが無ければ理由を返す。書き換えが None を返したら、ウインドウを除く。
    pub(super) fn try_withウインドウを書き換える(
        self,
        番号: ウインドウの番号,
        書き換え: impl FnOnce(メインでないウインドウ<P>) -> Option<メインでないウインドウ<P>>,
    ) -> Result<Self, 操作の適用Error> {
        let 位置 = self
            .並び
            .iter()
            .position(|ウインドウ| ウインドウ.番号() == 番号)
            .ok_or(操作の適用Error::ウインドウが無い)?;
        let mut 並び = self.並び;
        let ウインドウ = 並び.remove(位置);
        if let Some(書き換えたウインドウ) = 書き換え(ウインドウ) {
            並び.insert(位置, 書き換えたウインドウ);
        }
        Ok(Self { 並び, ..self })
    }
}
