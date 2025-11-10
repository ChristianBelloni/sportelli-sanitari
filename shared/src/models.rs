use std::fmt::{Debug, Display};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Priorita {
    Urgente,
    Breve,
    Differibile,
    Programmabile,
    Nessuna,
}

impl Priorita {
    pub const fn list() -> [Self; 5] {
        [
            Self::Urgente,
            Self::Breve,
            Self::Differibile,
            Self::Programmabile,
            Self::Nessuna,
        ]
    }
}

impl Display for Priorita {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Priorita::Urgente => f.write_str("Urgente"),
            Priorita::Breve => f.write_str("Breve"),
            Priorita::Differibile => f.write_str("Differibile"),
            Priorita::Programmabile => f.write_str("Programmabile"),
            Priorita::Nessuna => f.write_str("Nessuna"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VisitaEsame {
    Esame,
    PrimaVisita,
    VisitaDiControllo,
}

impl Display for VisitaEsame {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        Debug::fmt(&self, f)
    }
}

impl VisitaEsame {
    pub const fn list() -> [Self; 3] {
        [Self::Esame, Self::PrimaVisita, Self::VisitaDiControllo]
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Destinatario {
    ASST7Laghi,
    ASSTValleOlona,
    ATSInsubria,
    DifRegionale,
    ASST7LaghiEDiff,
    IRCCSPoliclinico,
    ASSTFateBeneFratelli,
    Sacco,
    ASSTPiniCTO,
    ASSTNordMilano,
    URPSanDonato,
    URPAuxologico,
    ATSMilano,
    ASSTSantiPaoloCarlo,
    URPCardiologicoMonzino,
    URPSanPioXHumanitas,
    URPGruppoMultimedica,
    URPOspedaleNiguarda,
    URPSanRaffaele,
    ASSTOvestMilano,
    IRCCSMaugeriPavia,
    DifensoreCivico,
    IRCCSNeurologicoCarloBesta,
    URPASSTBGOvest,
    URPIstitutoTumoriMilano,
    URPCasaDiCuraIGEA,
}

impl Display for Destinatario {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Destinatario::ASST7Laghi => f.write_str("ASST7Laghi"),
            Destinatario::ASSTValleOlona => f.write_str("ASSTValleOlona"),
            Destinatario::ATSInsubria => f.write_str("ATSInsubria"),
            Destinatario::DifRegionale => f.write_str("DifRegionale"),
            Destinatario::ASST7LaghiEDiff => f.write_str("ASST7LaghiEDiff"),
            Destinatario::IRCCSPoliclinico => f.write_str("IRCCSPoliclinico"),
            Destinatario::ASSTFateBeneFratelli => f.write_str("ASSTFateBeneFratelli"),
            Destinatario::Sacco => f.write_str("Sacco"),
            Destinatario::ASSTPiniCTO => f.write_str("ASSTPiniCTO"),
            Destinatario::ASSTNordMilano => f.write_str("ASSTNordMilano"),
            Destinatario::URPSanDonato => f.write_str("URPSanDonato"),
            Destinatario::URPAuxologico => f.write_str("URPAuxologico"),
            Destinatario::ATSMilano => f.write_str("ATSMilano"),
            Destinatario::ASSTSantiPaoloCarlo => f.write_str("ASSTSantiPaoloCarlo"),
            Destinatario::URPCardiologicoMonzino => f.write_str("URPCardiologicoMonzino"),
            Destinatario::URPSanPioXHumanitas => f.write_str("URPSanPioXHumanitas"),
            Destinatario::URPGruppoMultimedica => f.write_str("URPGruppoMultimedica"),
            Destinatario::URPOspedaleNiguarda => f.write_str("URPOspedaleNiguarda"),
            Destinatario::URPSanRaffaele => f.write_str("URPSanRaffaele"),
            Destinatario::ASSTOvestMilano => f.write_str("ASSTOvestMilano"),
            Destinatario::IRCCSMaugeriPavia => f.write_str("IRCCSMaugeriPavia"),
            Destinatario::DifensoreCivico => f.write_str("DifensoreCivico"),
            Destinatario::IRCCSNeurologicoCarloBesta => f.write_str("IRCCSNeurologicoCarloBesta"),
            Destinatario::URPASSTBGOvest => f.write_str("URPASSTBGOvest"),
            Destinatario::URPIstitutoTumoriMilano => f.write_str("URPIstitutoTumoriMilano"),
            Destinatario::URPCasaDiCuraIGEA => f.write_str("URPCasaDiCuraIGEA"),
        }
    }
}

impl Destinatario {
    pub const fn list() -> [Destinatario; 26] {
        [
            Self::ASST7Laghi,
            Self::ASSTValleOlona,
            Self::ATSInsubria,
            Self::DifRegionale,
            Self::ASST7LaghiEDiff,
            Self::IRCCSPoliclinico,
            Self::ASSTFateBeneFratelli,
            Self::Sacco,
            Self::ASSTPiniCTO,
            Self::ASSTNordMilano,
            Self::URPSanDonato,
            Self::URPAuxologico,
            Self::ATSMilano,
            Self::ASSTSantiPaoloCarlo,
            Self::URPCardiologicoMonzino,
            Self::URPSanPioXHumanitas,
            Self::URPGruppoMultimedica,
            Self::URPOspedaleNiguarda,
            Self::URPSanRaffaele,
            Self::ASSTOvestMilano,
            Self::IRCCSMaugeriPavia,
            Self::DifensoreCivico,
            Self::IRCCSNeurologicoCarloBesta,
            Self::URPASSTBGOvest,
            Self::URPIstitutoTumoriMilano,
            Self::URPCasaDiCuraIGEA,
        ]
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AreaClinica {
    Allergologia,
    Anestesia,
    Cardiologia,
    ChirurgiaGenerale,
    ChirurgiaVascolare,
    Dermatologia,
    Diagnostica,
    Endocrinologia,
    Gastroenterologia,
    Laboratorio,
    Riabilitazione,
    MedicinaNucleare,
    Nefrologia,
    Neurologia,
    Oculistica,
    Odontostomatologia,
    Oncologia,
    Ortopedia,
    Ginecologia,
    Otorinolaringoiatria,
    Pneumologia,
    PsichiatriaPsicologiaPsicoterapia,
    Radioterapia,
    Reumatologia,
    Senologia,
    Urologia,
    Altro(String),
}

impl Display for AreaClinica {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AreaClinica::Allergologia => f.write_str("Allergologia"),
            AreaClinica::Anestesia => f.write_str("Anestesia"),
            AreaClinica::Cardiologia => f.write_str("Cardiologia"),
            AreaClinica::ChirurgiaGenerale => f.write_str("ChirurgiaGenerale"),
            AreaClinica::ChirurgiaVascolare => f.write_str("ChirurgiaVascolare"),
            AreaClinica::Dermatologia => f.write_str("Dermatologia"),
            AreaClinica::Diagnostica => f.write_str("Diagnostica"),
            AreaClinica::Endocrinologia => f.write_str("Endocrinologia"),
            AreaClinica::Gastroenterologia => f.write_str("Gastroenterologia"),
            AreaClinica::Laboratorio => f.write_str("Laboratorio"),
            AreaClinica::Riabilitazione => f.write_str("Riabilitazione"),
            AreaClinica::MedicinaNucleare => f.write_str("MedicinaNucleare"),
            AreaClinica::Nefrologia => f.write_str("Nefrologia"),
            AreaClinica::Neurologia => f.write_str("Neurologia"),
            AreaClinica::Oculistica => f.write_str("Oculistica"),
            AreaClinica::Odontostomatologia => f.write_str("Odontostomatologia"),
            AreaClinica::Oncologia => f.write_str("Oncologia"),
            AreaClinica::Ortopedia => f.write_str("Ortopedia"),
            AreaClinica::Ginecologia => f.write_str("Ginecologia"),
            AreaClinica::Otorinolaringoiatria => f.write_str("Otorinolaringoiatria"),
            AreaClinica::Pneumologia => f.write_str("Pneumologia"),
            AreaClinica::PsichiatriaPsicologiaPsicoterapia => {
                f.write_str("PsichiatriaPsicologiaPsicoterapia")
            }
            AreaClinica::Radioterapia => f.write_str("Radioterapia"),
            AreaClinica::Reumatologia => f.write_str("Reumatologia"),
            AreaClinica::Senologia => f.write_str("Senologia"),
            AreaClinica::Urologia => f.write_str("Urologia"),
            AreaClinica::Altro(_) => f.write_str("Altro"),
        }
    }
}

impl AreaClinica {
    pub const fn list() -> [Self; 27] {
        [
            Self::Allergologia,
            Self::Anestesia,
            Self::Cardiologia,
            Self::ChirurgiaGenerale,
            Self::ChirurgiaVascolare,
            Self::Dermatologia,
            Self::Diagnostica,
            Self::Endocrinologia,
            Self::Gastroenterologia,
            Self::Laboratorio,
            Self::Riabilitazione,
            Self::MedicinaNucleare,
            Self::Nefrologia,
            Self::Neurologia,
            Self::Oculistica,
            Self::Odontostomatologia,
            Self::Oncologia,
            Self::Ortopedia,
            Self::Ginecologia,
            Self::Otorinolaringoiatria,
            Self::Pneumologia,
            Self::PsichiatriaPsicologiaPsicoterapia,
            Self::Radioterapia,
            Self::Reumatologia,
            Self::Senologia,
            Self::Urologia,
            Self::Altro(String::new()),
        ]
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Inadempimento {
    Sospensione,
    Tempo,
    Luogo,
    Altro(String),
}

impl Inadempimento {
    pub const fn list() -> [Self; 4] {
        [
            Self::Sospensione,
            Self::Tempo,
            Self::Luogo,
            Self::Altro(String::new()),
        ]
    }
}

impl Display for Inadempimento {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Inadempimento::Sospensione => f.write_str("Sospensione"),
            Inadempimento::Tempo => f.write_str("Tempo"),
            Inadempimento::Luogo => f.write_str("Luogo"),
            Inadempimento::Altro(_) => f.write_str("Altro"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Sesso {
    Uomo,
    Donna,
    Altro(String),
}

impl Display for Sesso {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Sesso::Uomo => f.write_str("Uomo"),
            Sesso::Donna => f.write_str("Donna"),
            Sesso::Altro(_) => f.write_str("Altro"),
        }
    }
}

pub enum Sportello {
    VaAcli,
    VaColce,
    VaCgil,
    Gratosoglio,
    BaiaDeRe,
}

impl Display for Sportello {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Sportello::VaAcli => todo!(),
            Sportello::VaColce => todo!(),
            Sportello::VaCgil => todo!(),
            Sportello::Gratosoglio => todo!(),
            Sportello::BaiaDeRe => f.write_str("Baia de re"),
        }
    }
}
