pub const LANG_COUNT: usize = 20;

/// 12-character-safe localization pack for the Siemens C11 3×12 alphanumeric LCD.
#[derive(Debug, Clone, Copy)]
pub struct LangPack {
    pub code: &'static str,
    pub name: &'static str,
    pub menu: &'static str,
    pub names: &'static str,
    pub phonebook: &'static str,
    pub sms: &'static str,
    pub call_lists: &'static str,
    pub settings: &'static str,
    pub dialed: &'static str,
    pub received: &'static str,
    pub missed: &'static str,
    pub calling: &'static str,
    pub incoming: &'static str,
    pub locked: &'static str,
    pub no_entries: &'static str,
    pub sent: &'static str,
    pub silent: &'static str,
    pub language: &'static str,
    pub ringtone: &'static str,
    pub color: &'static str,
}

macro_rules! pack {
    ($code:expr, $name:expr, $menu:expr, $names:expr, $pb:expr, $sms:expr, $cl:expr, $set:expr, $dia:expr, $rec:expr, $mis:expr, $cal:expr, $inc:expr, $lck:expr, $noe:expr, $snt:expr, $sil:expr, $lng:expr, $rng:expr, $col:expr) => {
        LangPack {
            code: $code,
            name: $name,
            menu: $menu,
            names: $names,
            phonebook: $pb,
            sms: $sms,
            call_lists: $cl,
            settings: $set,
            dialed: $dia,
            received: $rec,
            missed: $mis,
            calling: $cal,
            incoming: $inc,
            locked: $lck,
            no_entries: $noe,
            sent: $snt,
            silent: $sil,
            language: $lng,
            ringtone: $rng,
            color: $col,
        }
    };
}

pub const LANGUAGES: [LangPack; LANG_COUNT] = [
    pack!("EN", "English", "Menu", "Names", "Phonebook", "Messages", "Call Lists", "Settings", "Dialed", "Received", "Missed", "Calling...", "Incoming", "Keys Locked", "Empty", "SMS Sent!", "Silent", "Language", "Ringtone", "Casing"),
    pack!("DE", "Deutsch", "Menu", "Namen", "Telefonbuch", "Meldungen", "Anrufliste", "Einstell.", "Gewahlt", "Angenommen", "Entgangen", "Rufe an...", "Anruf", "Tastensperr", "Leer", "Gesendet!", "Lautlos", "Sprache", "Klingelton", "Gehause"),
    pack!("FR", "Francais", "Menu", "Noms", "Repertoire", "Messages", "Appels", "Reglages", "Emis", "Recus", "Manques", "Appel...", "Entrant", "Verrouille", "Vide", "Envoye!", "Silencieux", "Langue", "Sonnerie", "Coque"),
    pack!("IT", "Italiano", "Menu", "Nomi", "Rubrica", "Messaggi", "Chiamate", "Impostaz.", "Effettuate", "Ricevute", "Perse", "Chiamata...", "In arrivo", "Bloccato", "Vuoto", "Inviato!", "Silenzioso", "Lingua", "Suoneria", "Cover"),
    pack!("ES", "Espanol", "Menu", "Nomb.", "Agenda", "Mensajes", "Llamadas", "Ajustes", "Realizadas", "Recibidas", "Perdidas", "Llamando...", "Entrante", "Bloqueado", "Vacio", "Enviado!", "Silencio", "Idioma", "Tono", "Carcasa"),
    pack!("PT", "Portugues", "Menu", "Nomes", "Agenda", "Mensagens", "Chamadas", "Definicoes", "Efetuadas", "Recebidas", "Perdidas", "A ligar...", "A receber", "Bloqueado", "Vazio", "Enviado!", "Silencio", "Idioma", "Toque", "Capa"),
    pack!("NL", "Nederlands", "Menu", "Namen", "Telefoonbk", "Berichten", "Oproepen", "Instell.", "Gekozen", "Ontvangen", "Gemist", "Bellen...", "Inkomend", "Vergrendeld", "Leeg", "Verzonden!", "Stil", "Taal", "Beltoon", "Kleur"),
    pack!("SV", "Svenska", "Meny", "Namn", "Telefonbok", "Meddel.", "Samtal", "Installn.", "Uppringda", "Mottagna", "Missade", "Ringer...", "Inkommande", "Last", "Tom", "Skickat!", "Tyst", "Sprak", "Ringsignal", "Farg"),
    pack!("DA", "Dansk", "Menu", "Navne", "Telefonbog", "Beskeder", "Opkald", "Indstill.", "Udgående", "Modtagne", "Ubesvaret", "Ringer...", "Indgaende", "Laast", "Tom", "Sendt!", "Lydlos", "Sprog", "Ringetone", "Farve"),
    pack!("NO", "Norsk", "Meny", "Navn", "Telefonbok", "Meldinger", "Anrop", "Innst.", "Oppringt", "Mottatt", "Tapt", "Ringer...", "Innkommende", "Last", "Tom", "Sendt!", "Stille", "Sprak", "Ringetone", "Farge"),
    pack!("FI", "Suomi", "Valik", "Nimet", "Puhelinlu.", "Viestit", "Puhelut", "Asetukset", "Soitetut", "Vastatut", "Vastaam.", "Soittaa...", "Saapuva", "Lukittu", "Tyhja", "Lahetetty!", "Aaneton", "Kieli", "Soittoaani", "Vari"),
    pack!("PL", "Polski", "Menu", "Nazwy", "Ksiazka", "Wiadomosci", "Polaczenia", "Ustawienia", "Wybrane", "Odebrane", "Nieodebr.", "Dzwonie...", "Przychodz.", "Blokada", "Pusto", "Wyslano!", "Cichy", "Jezyk", "Dzwonek", "Obudowa"),
    pack!("CS", "Cestina", "Menu", "Jmena", "Seznam", "Zpravy", "Hovory", "Nastaveni", "Odchozi", "Prichozi", "Zmeskane", "Volani...", "Prichozi", "Zamceno", "Prazdne", "Odeslano!", "Tichy", "Jazyk", "Vyzvaneni", "Kryt"),
    pack!("HU", "Magyar", "Menu", "Nevek", "Telefonkony", "Uzenetek", "Hivasok", "Beallitas", "Tarcsazott", "Fogadott", "Nem fogad.", "Hivas...", "Bejovo", "Zarolva", "Ures", "Elkuldve!", "Nema", "Nyelv", "Csengohang", "Szin"),
    pack!("TR", "Turkce", "Menu", "Isim", "Rehber", "Mesajlar", "Aramalar", "Ayarlar", "Aranan", "Gelen", "Cevapsiz", "Araniyor...", "Gelen", "Kilitli", "Bos", "Gonderildi!", "Sessiz", "Dil", "Zil Sesi", "Renk"),
    pack!("EL", "Ellinika", "Menou", "Onom.", "Katalogos", "Minymata", "Kliseis", "Rythmiseis", "Exerchom.", "Eiserchom.", "Anapant.", "Klisi...", "Eiserchom.", "Kleidomeno", "Keno", "Estali!", "Siopiro", "Glossa", "Ichos", "Chroma"),
    pack!("RU", "Russkiy", "Menyu", "Imena", "Kniga", "Soobsch.", "Zvonki", "Nastroiki", "Ishod.", "Vhod.", "Propush.", "Vyzov...", "Vhodyasch.", "Zablokir.", "Pusto", "Otpravl.!", "Bezzvuch.", "Yazyk", "Melodiya", "Korpus"),
    pack!("HR", "Hrvatski", "Izbor", "Imena", "Imenik", "Poruke", "Pozivi", "Postavke", "Birani", "Primljeni", "Propusteni", "Zovem...", "Dolazni", "Zakljucano", "Prazno", "Poslano!", "Tiho", "Jezik", "Zvono", "Boja"),
    pack!("SK", "Slovencina", "Menu", "Mena", "Zoznam", "Spravy", "Hovory", "Nastavenia", "Odchadz.", "Prichadz.", "Zmeskane", "Volanie...", "Prichadz.", "Zamknute", "Prazdne", "Odoslane!", "Tichy", "Jazyk", "Zvonenie", "Kryt"),
    pack!("RO", "Romana", "Meniu", "Nume", "Agenda", "Mesaje", "Apeluri", "Setari", "Efectuate", "Primite", "Pierdute", "Apelare...", "Primit", "Blocat", "Gol", "Trimis!", "Silentios", "Limba", "Ton apel", "Culoare"),
];

pub fn get_lang(idx: u8) -> &'static LangPack {
    let i = (idx as usize) % LANG_COUNT;
    &LANGUAGES[i]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_20_languages_fit_12_char_lcd() {
        assert_eq!(LANGUAGES.len(), 20);
        for lang in &LANGUAGES {
            for field in [
                lang.code,
                lang.name,
                lang.menu,
                lang.names,
                lang.phonebook,
                lang.sms,
                lang.call_lists,
                lang.settings,
                lang.dialed,
                lang.received,
                lang.missed,
                lang.calling,
                lang.incoming,
                lang.locked,
                lang.no_entries,
                lang.sent,
                lang.silent,
                lang.language,
                lang.ringtone,
                lang.color,
            ] {
                assert!(
                    field.len() <= 12,
                    "Lang {} field '{}' exceeds 12 chars ({})",
                    lang.code,
                    field,
                    field.len()
                );
            }
        }
    }
}
