// Upload ke pihak ketiga dibuang di LeShot.
// Enum Expiry dipertahankan hanya supaya tipe menu lama tetap kompilasi;
// tombol Upload tidak ditampilkan di toolbar LeShot.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Expiry {
    H1,
    H12,
    H24,
    H72,
}
impl Expiry {
    pub(crate) const ALL: [Expiry; 4] = [Expiry::H1, Expiry::H12, Expiry::H24, Expiry::H72];
}
