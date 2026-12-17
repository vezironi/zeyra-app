//! Akıllı Bakım: araçların son sonuçlarını özetler ve Güvenli öğeleri tek onayla taşır.
use crate::app::{lock, App};
use crate::engine::{CleanReport, ScanSlot};
use crate::error::CoreError;
use crate::model::{Safety, ScanId, ScanItem};
use serde::Serialize;
use std::path::PathBuf;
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
        for i in &cleanup {
            add(if is_safe_pick(i) { &mut safe } else { &mut review }, i.fingerprint.bytes);
        }
        let left: Vec<ScanItem> =
            lock(&self.engine).slot_items(ScanSlot::Leftovers).map(|(_, i)| i.to_vec()).unwrap_or_default();
        let leftovers = lock(&self.engine).slot_items(ScanSlot::Leftovers).map(|_| {
            let mut total = Amount::default();
            left.iter().for_each(|i| add(&mut total, i.fingerprint.bytes));
            total
        });

        let mut freeable = safe.bytes + review.bytes;
        let in_cleanup = |p: &std::path::Path| cleanup.iter().any(|c| p.starts_with(&c.path));
        // Kalıntının içindeki Temizlik öğeleri zaten sayıldı; kalıntıdan düşülür.
        for l in left.iter().filter(|l| !in_cleanup(&l.path)) {
            let inner: u64 =
                cleanup.iter().filter(|c| c.path.starts_with(&l.path)).map(|c| c.fingerprint.bytes).sum();
            freeable += l.fingerprint.bytes.saturating_sub(inner);
        }
        // Kopyalar için: Temizlik'in veya bir kalıntının götürdüğü dosya.
        let cleaned: Vec<PathBuf> =
            cleanup.into_iter().map(|i| i.path).chain(left.iter().map(|l| l.path.clone())).collect();
        let covered = |item: &ScanItem| cleaned.iter().any(|c| item.path.starts_with(c));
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
        CareSummary { scan_id, safe, review, duplicates, leftovers, large, freeable_bytes: freeable }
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
