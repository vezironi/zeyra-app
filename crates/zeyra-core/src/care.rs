//! Akıllı Bakım: araçların son sonuçlarını özetler ve Güvenli öğeleri tek onayla taşır.
use crate::app::{lock, App};
use crate::engine::{CleanReport, ScanSlot};
use crate::error::CoreError;
use crate::model::{Safety, ScanId, ScanItem};
use serde::Serialize;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use ts_rs::TS;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Amount {
    pub count: u32,
    #[ts(type = "number")]
    pub bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct CareSummary {
    /// Güncel Temizlik taraması; hiç yapılmadıysa `None`.
    pub scan_id: Option<ScanId>,
    /// Tek onayla taşınacak öğeler.
    pub safe: Amount,
    /// Temizlik'in geri kalanı; kullanıcı inceler.
    pub review: Amount,
    /// Açık bir program (ör. tarayıcı) yüzünden şimdilik taşınamayanlar; toplama girmez.
    pub blocked: Amount,
    /// Grup sayısı ve her grupta biri kalınca açılacak yer; kopyalar aranmadıysa `None`.
    pub duplicates: Option<Amount>,
    /// Zeyra ile kaldırılan uygulamaların kalıntıları; aranmadıysa `None`. Toplama girer.
    pub leftovers: Option<Amount>,
    /// Toplama girmez; disk dizini yoksa `None`.
    pub large: Option<Amount>,
    /// Güvenli, İncele ve kopyalar; aynı dosya bir kez.
    #[ts(type = "number")]
    pub freeable_bytes: u64,
}

/// Akıllı Bakım'ın tek onayla taşıyabileceği öğe.
pub(crate) fn is_safe_pick(item: &ScanItem) -> bool {
    item.safety == Safety::Safe && item.blocked_by.is_none() && item.reversible
}

fn add(a: &mut Amount, bytes: u64) {
    a.count += 1;
    a.bytes += bytes;
}

impl App {
    /// Yeni tarama kaydetmez; açık listelerin kimlikleri geçerli kalır.
    pub fn care_summary(&self) -> CareSummary {
        let (scan_id, cleanup) = match lock(&self.engine).slot_items(ScanSlot::Cleanup) {
            Some((id, items)) => (Some(id.clone()), items.to_vec()),
            None => (None, vec![]),
        };
        let mut safe = Amount::default();
        let mut review = Amount::default();
        let mut blocked = Amount::default();
        for i in &cleanup {
            // Yalnızca açık bir program yüzünden bekleyenler; geri alınamaz öğe (ör. apt önbelleği)
            // tarayıcıyla ilgisizdir, incelemeye girer.
            let to = if i.blocked_by.is_some() {
                &mut blocked
            } else if is_safe_pick(i) {
                &mut safe
            } else {
                &mut review
            };
            add(to, i.fingerprint.bytes);
        }
        // Taşınabilecekler; engelliler toplama ve kopya karşılaştırmasına girmez.
        let cleanup: Vec<ScanItem> = cleanup.into_iter().filter(|i| i.blocked_by.is_none()).collect();
        let left: Vec<ScanItem> =
            lock(&self.engine).slot_items(ScanSlot::Leftovers).map(|(_, i)| i.to_vec()).unwrap_or_default();
        let leftovers = lock(&self.engine).slot_items(ScanSlot::Leftovers).map(|_| {
            let mut total = Amount::default();
            left.iter().for_each(|i| add(&mut total, i.fingerprint.bytes));
            total
        });

        let mut freeable = safe.bytes + review.bytes;
        // Yol kümesi: bir yolun kendisi ya da üst klasörlerinden biri kümedeyse "içinde"dir (doğrusal).
        let cleanup_paths: HashSet<&Path> = cleanup.iter().map(|c| c.path.as_path()).collect();
        let in_cleanup = |p: &Path| p.ancestors().any(|a| cleanup_paths.contains(a));
        // Kalıntının içindeki Temizlik öğeleri zaten sayıldı; kalıntıdan düşülür.
        for l in left.iter().filter(|l| !in_cleanup(&l.path)) {
            let inner: u64 =
                cleanup.iter().filter(|c| c.path.starts_with(&l.path)).map(|c| c.fingerprint.bytes).sum();
            freeable += l.fingerprint.bytes.saturating_sub(inner);
        }
        // Kopyalar için: Temizlik'in veya bir kalıntının götürdüğü dosya.
        let cleaned: HashSet<PathBuf> =
            cleanup.iter().map(|i| i.path.clone()).chain(left.iter().map(|l| l.path.clone())).collect();
        let covered = |item: &ScanItem| item.path.ancestors().any(|a| cleaned.contains(a));
        let duplicates = self.duplicate_candidates().map(|groups| {
            let mut total = Amount::default();
            for group in groups {
                let extra = |bytes: Vec<u64>| bytes.iter().sum::<u64>() - bytes.iter().max().unwrap_or(&0);
                add(&mut total, extra(group.iter().map(|(_, f)| f.bytes).collect()));
                // Temizlik'in götürdüğü kopya bir kez sayılır; kalanlardan biri yerinde kalır.
                freeable += extra(group.iter().filter(|(i, _)| !covered(i)).map(|(_, f)| f.bytes).collect());
            }
            total
        });
        // Eşik ayardan; Büyük Dosyalar ekranının açılış eşiğiyle aynı.
        let threshold = self.startup().settings.large_threshold_mb.max(1) << 20;
        let large = self.large_candidates(threshold).map(|files| {
            let mut total = Amount::default();
            files.iter().for_each(|(_, f)| add(&mut total, f.bytes));
            total
        });
        CareSummary { scan_id, safe, review, blocked, duplicates, leftovers, large, freeable_bytes: freeable }
    }

    /// Güncel Temizlik taramasındaki bütün Güvenli öğeleri taşır. Seçimi çekirdek yapar;
    /// arayüzün gönderdiği bir liste yoktur.
    pub fn clean_safe(
        &self,
        scan: &str,
        progress: &mut dyn FnMut(usize, usize),
    ) -> Result<CleanReport, CoreError> {
        let ids: Vec<_> = match lock(&self.engine).slot_items(ScanSlot::Cleanup) {
            Some((id, items)) if id == scan => {
                items.iter().filter(|i| is_safe_pick(i)).map(|i| i.id.clone()).collect()
            }
            _ => return Err(CoreError::ScanExpired),
        };
        self.clean(scan, &ids, progress)
    }
}
