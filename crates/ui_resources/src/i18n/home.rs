use gpui::SharedString;

use super::{Lang, active};

pub struct HomeStrings {
    pub home: SharedString,
    pub home_desc: SharedString,
    pub history: SharedString,
    pub recently_played: SharedString,
    pub recently_added: SharedString,
    pub most_played: SharedString,
    pub last_90_days: SharedString,
    pub forgotten: SharedString,
    pub empty: SharedString,
    pub history_empty: SharedString,
    pub today: SharedString,
    pub yesterday: SharedString,
    pub date_format: SharedString,
}

pub fn home_strings() -> &'static HomeStrings {
    for_lang(active())
}

fn for_lang(lang: Lang) -> &'static HomeStrings {
    match lang {
        Lang::En => &EN,
        Lang::Zh => &ZH,
        Lang::Pt => &PT,
        Lang::Ru => &RU,
        Lang::Ja => &JA,
        Lang::De => &DE,
        Lang::Fr => &FR,
        Lang::Es => &ES,
        Lang::Uk => &UK,
        Lang::Vi => &VI,
        Lang::Th => &TH,
        Lang::Pl => &PL,
        Lang::Tr => &TR,
        Lang::Id => &ID,
        Lang::Ko => &KO,
        Lang::It => &IT,
        Lang::Cs => &CS,
        Lang::Nl => &NL,
        Lang::Sv => &SV,
        Lang::Hi => &HI,
    }
}

static EN: HomeStrings = HomeStrings {
    home: SharedString::new_static("Home"),
    home_desc: SharedString::new_static(
        "Shows the Home tab: recently played, recently added, most played and forgotten albums, and your listening history.",
    ),
    history: SharedString::new_static("History"),
    recently_played: SharedString::new_static("Recently played"),
    recently_added: SharedString::new_static("Recently added"),
    most_played: SharedString::new_static("Most played"),
    last_90_days: SharedString::new_static("Last 90 days"),
    forgotten: SharedString::new_static("Forgotten favorites"),
    empty: SharedString::new_static("Play some music and it will show up here."),
    history_empty: SharedString::new_static("Tracks you play will show up here."),
    today: SharedString::new_static("Today"),
    yesterday: SharedString::new_static("Yesterday"),
    date_format: SharedString::new_static("%B %-d, %Y"),
};

static ZH: HomeStrings = HomeStrings {
    home: SharedString::new_static("主页"),
    home_desc: SharedString::new_static(
        "显示“主页”标签页：最近播放、最近添加、最常播放和被遗忘的专辑，以及播放历史。",
    ),
    history: SharedString::new_static("播放历史"),
    recently_played: SharedString::new_static("最近播放"),
    recently_added: SharedString::new_static("最近添加"),
    most_played: SharedString::new_static("最常播放"),
    last_90_days: SharedString::new_static("最近 90 天"),
    forgotten: SharedString::new_static("被遗忘的最爱"),
    empty: SharedString::new_static("播放一些音乐后，这里会显示内容。"),
    history_empty: SharedString::new_static("播放过的曲目会显示在这里。"),
    today: SharedString::new_static("今天"),
    yesterday: SharedString::new_static("昨天"),
    date_format: SharedString::new_static("%Y/%-m/%-d"),
};

static PT: HomeStrings = HomeStrings {
    home: SharedString::new_static("Início"),
    home_desc: SharedString::new_static(
        "Mostra a aba Início: álbuns tocados recentemente, adicionados recentemente, mais tocados e esquecidos, e o seu histórico de audição.",
    ),
    history: SharedString::new_static("Histórico"),
    recently_played: SharedString::new_static("Tocados recentemente"),
    recently_added: SharedString::new_static("Adicionados recentemente"),
    most_played: SharedString::new_static("Mais tocados"),
    last_90_days: SharedString::new_static("Últimos 90 dias"),
    forgotten: SharedString::new_static("Favoritos esquecidos"),
    empty: SharedString::new_static("Toque alguma música e ela aparecerá aqui."),
    history_empty: SharedString::new_static("As faixas que você tocar aparecerão aqui."),
    today: SharedString::new_static("Hoje"),
    yesterday: SharedString::new_static("Ontem"),
    date_format: SharedString::new_static("%d/%m/%Y"),
};

static RU: HomeStrings = HomeStrings {
    home: SharedString::new_static("Главная"),
    home_desc: SharedString::new_static(
        "Показывает вкладку «Главная»: недавно прослушанные, недавно добавленные, самые прослушиваемые и забытые альбомы, а также историю прослушивания.",
    ),
    history: SharedString::new_static("История"),
    recently_played: SharedString::new_static("Недавно прослушанные"),
    recently_added: SharedString::new_static("Недавно добавленные"),
    most_played: SharedString::new_static("Чаще всего слушаете"),
    last_90_days: SharedString::new_static("За 90 дней"),
    forgotten: SharedString::new_static("Забытые любимые"),
    empty: SharedString::new_static("Включите музыку, и она появится здесь."),
    history_empty: SharedString::new_static("Здесь появятся треки, которые вы слушали."),
    today: SharedString::new_static("Сегодня"),
    yesterday: SharedString::new_static("Вчера"),
    date_format: SharedString::new_static("%d.%m.%Y"),
};

static JA: HomeStrings = HomeStrings {
    home: SharedString::new_static("ホーム"),
    home_desc: SharedString::new_static(
        "「ホーム」タブを表示します：最近再生した、最近追加した、よく聴く、しばらく聴いていないアルバムと再生履歴。",
    ),
    history: SharedString::new_static("再生履歴"),
    recently_played: SharedString::new_static("最近再生した項目"),
    recently_added: SharedString::new_static("最近追加した項目"),
    most_played: SharedString::new_static("よく聴くアルバム"),
    last_90_days: SharedString::new_static("過去90日間"),
    forgotten: SharedString::new_static("しばらく聴いていないお気に入り"),
    empty: SharedString::new_static("音楽を再生すると、ここに表示されます。"),
    history_empty: SharedString::new_static("再生した曲がここに表示されます。"),
    today: SharedString::new_static("今日"),
    yesterday: SharedString::new_static("昨日"),
    date_format: SharedString::new_static("%Y/%m/%d"),
};

static DE: HomeStrings = HomeStrings {
    home: SharedString::new_static("Start"),
    home_desc: SharedString::new_static(
        "Zeigt den Start-Tab: zuletzt gespielte, zuletzt hinzugefügte, meistgespielte und vergessene Alben sowie deinen Hörverlauf.",
    ),
    history: SharedString::new_static("Verlauf"),
    recently_played: SharedString::new_static("Zuletzt gespielt"),
    recently_added: SharedString::new_static("Zuletzt hinzugefügt"),
    most_played: SharedString::new_static("Meistgespielt"),
    last_90_days: SharedString::new_static("Letzte 90 Tage"),
    forgotten: SharedString::new_static("Vergessene Favoriten"),
    empty: SharedString::new_static("Spiel etwas Musik ab, dann erscheint sie hier."),
    history_empty: SharedString::new_static("Hier erscheinen die Titel, die du abspielst."),
    today: SharedString::new_static("Heute"),
    yesterday: SharedString::new_static("Gestern"),
    date_format: SharedString::new_static("%d.%m.%Y"),
};

static FR: HomeStrings = HomeStrings {
    home: SharedString::new_static("Accueil"),
    home_desc: SharedString::new_static(
        "Affiche l'onglet Accueil : albums écoutés récemment, ajoutés récemment, les plus écoutés et oubliés, ainsi que votre historique d'écoute.",
    ),
    history: SharedString::new_static("Historique"),
    recently_played: SharedString::new_static("Écoutés récemment"),
    recently_added: SharedString::new_static("Ajoutés récemment"),
    most_played: SharedString::new_static("Les plus écoutés"),
    last_90_days: SharedString::new_static("90 derniers jours"),
    forgotten: SharedString::new_static("Favoris oubliés"),
    empty: SharedString::new_static("Écoutez de la musique et elle apparaîtra ici."),
    history_empty: SharedString::new_static("Les titres que vous écoutez apparaîtront ici."),
    today: SharedString::new_static("Aujourd'hui"),
    yesterday: SharedString::new_static("Hier"),
    date_format: SharedString::new_static("%d/%m/%Y"),
};

static ES: HomeStrings = HomeStrings {
    home: SharedString::new_static("Inicio"),
    home_desc: SharedString::new_static(
        "Muestra la pestaña Inicio: álbumes escuchados recientemente, añadidos recientemente, más escuchados y olvidados, y tu historial de escucha.",
    ),
    history: SharedString::new_static("Historial"),
    recently_played: SharedString::new_static("Escuchados recientemente"),
    recently_added: SharedString::new_static("Añadidos recientemente"),
    most_played: SharedString::new_static("Más escuchados"),
    last_90_days: SharedString::new_static("Últimos 90 días"),
    forgotten: SharedString::new_static("Favoritos olvidados"),
    empty: SharedString::new_static("Reproduce algo de música y aparecerá aquí."),
    history_empty: SharedString::new_static("Las canciones que reproduzcas aparecerán aquí."),
    today: SharedString::new_static("Hoy"),
    yesterday: SharedString::new_static("Ayer"),
    date_format: SharedString::new_static("%d/%m/%Y"),
};

static UK: HomeStrings = HomeStrings {
    home: SharedString::new_static("Головна"),
    home_desc: SharedString::new_static(
        "Показує вкладку «Головна»: нещодавно прослухані, нещодавно додані, найчастіше прослухувані й забуті альбоми, а також історію прослуховування.",
    ),
    history: SharedString::new_static("Історія"),
    recently_played: SharedString::new_static("Нещодавно прослухані"),
    recently_added: SharedString::new_static("Нещодавно додані"),
    most_played: SharedString::new_static("Найчастіше слухаєте"),
    last_90_days: SharedString::new_static("За 90 днів"),
    forgotten: SharedString::new_static("Забуті улюблені"),
    empty: SharedString::new_static("Увімкніть музику, і вона з’явиться тут."),
    history_empty: SharedString::new_static("Тут з’являться треки, які ви слухали."),
    today: SharedString::new_static("Сьогодні"),
    yesterday: SharedString::new_static("Учора"),
    date_format: SharedString::new_static("%d.%m.%Y"),
};

static VI: HomeStrings = HomeStrings {
    home: SharedString::new_static("Trang chủ"),
    home_desc: SharedString::new_static(
        "Hiển thị tab Trang chủ: album nghe gần đây, mới thêm, nghe nhiều nhất và bị lãng quên, cùng lịch sử nghe của bạn.",
    ),
    history: SharedString::new_static("Lịch sử"),
    recently_played: SharedString::new_static("Nghe gần đây"),
    recently_added: SharedString::new_static("Mới thêm gần đây"),
    most_played: SharedString::new_static("Nghe nhiều nhất"),
    last_90_days: SharedString::new_static("90 ngày qua"),
    forgotten: SharedString::new_static("Yêu thích bị lãng quên"),
    empty: SharedString::new_static("Hãy phát nhạc và nội dung sẽ xuất hiện ở đây."),
    history_empty: SharedString::new_static("Các bài hát bạn phát sẽ xuất hiện ở đây."),
    today: SharedString::new_static("Hôm nay"),
    yesterday: SharedString::new_static("Hôm qua"),
    date_format: SharedString::new_static("%d/%m/%Y"),
};

static TH: HomeStrings = HomeStrings {
    home: SharedString::new_static("หน้าแรก"),
    home_desc: SharedString::new_static(
        "แสดงแท็บหน้าแรก: อัลบั้มที่เล่นล่าสุด เพิ่มล่าสุด เล่นบ่อยที่สุด และที่ลืมไปแล้ว พร้อมประวัติการฟัง",
    ),
    history: SharedString::new_static("ประวัติ"),
    recently_played: SharedString::new_static("เล่นล่าสุด"),
    recently_added: SharedString::new_static("เพิ่มล่าสุด"),
    most_played: SharedString::new_static("เล่นบ่อยที่สุด"),
    last_90_days: SharedString::new_static("90 วันที่ผ่านมา"),
    forgotten: SharedString::new_static("เพลงโปรดที่ลืมไปแล้ว"),
    empty: SharedString::new_static("เล่นเพลงแล้วจะแสดงที่นี่"),
    history_empty: SharedString::new_static("เพลงที่คุณเล่นจะแสดงที่นี่"),
    today: SharedString::new_static("วันนี้"),
    yesterday: SharedString::new_static("เมื่อวาน"),
    date_format: SharedString::new_static("%d/%m/%Y"),
};

static PL: HomeStrings = HomeStrings {
    home: SharedString::new_static("Start"),
    home_desc: SharedString::new_static(
        "Pokazuje kartę Start: ostatnio odtwarzane, ostatnio dodane, najczęściej odtwarzane i zapomniane albumy oraz historię słuchania.",
    ),
    history: SharedString::new_static("Historia"),
    recently_played: SharedString::new_static("Ostatnio odtwarzane"),
    recently_added: SharedString::new_static("Ostatnio dodane"),
    most_played: SharedString::new_static("Najczęściej odtwarzane"),
    last_90_days: SharedString::new_static("Ostatnie 90 dni"),
    forgotten: SharedString::new_static("Zapomniane ulubione"),
    empty: SharedString::new_static("Włącz muzykę, a pojawi się tutaj."),
    history_empty: SharedString::new_static("Tutaj pojawią się odtwarzane utwory."),
    today: SharedString::new_static("Dzisiaj"),
    yesterday: SharedString::new_static("Wczoraj"),
    date_format: SharedString::new_static("%d.%m.%Y"),
};

static TR: HomeStrings = HomeStrings {
    home: SharedString::new_static("Ana sayfa"),
    home_desc: SharedString::new_static(
        "Ana sayfa sekmesini gösterir: son çalınan, son eklenen, en çok çalınan ve unutulan albümler ile dinleme geçmişiniz.",
    ),
    history: SharedString::new_static("Geçmiş"),
    recently_played: SharedString::new_static("Son çalınanlar"),
    recently_added: SharedString::new_static("Son eklenenler"),
    most_played: SharedString::new_static("En çok çalınanlar"),
    last_90_days: SharedString::new_static("Son 90 gün"),
    forgotten: SharedString::new_static("Unutulan favoriler"),
    empty: SharedString::new_static("Biraz müzik çalın, burada görünecek."),
    history_empty: SharedString::new_static("Çaldığınız parçalar burada görünecek."),
    today: SharedString::new_static("Bugün"),
    yesterday: SharedString::new_static("Dün"),
    date_format: SharedString::new_static("%d.%m.%Y"),
};

static ID: HomeStrings = HomeStrings {
    home: SharedString::new_static("Beranda"),
    home_desc: SharedString::new_static(
        "Menampilkan tab Beranda: album yang baru diputar, baru ditambahkan, paling sering diputar, dan terlupakan, serta riwayat mendengarkan Anda.",
    ),
    history: SharedString::new_static("Riwayat"),
    recently_played: SharedString::new_static("Baru diputar"),
    recently_added: SharedString::new_static("Baru ditambahkan"),
    most_played: SharedString::new_static("Paling sering diputar"),
    last_90_days: SharedString::new_static("90 hari terakhir"),
    forgotten: SharedString::new_static("Favorit yang terlupakan"),
    empty: SharedString::new_static("Putar musik dan akan muncul di sini."),
    history_empty: SharedString::new_static("Lagu yang Anda putar akan muncul di sini."),
    today: SharedString::new_static("Hari ini"),
    yesterday: SharedString::new_static("Kemarin"),
    date_format: SharedString::new_static("%d/%m/%Y"),
};

static KO: HomeStrings = HomeStrings {
    home: SharedString::new_static("홈"),
    home_desc: SharedString::new_static(
        "홈 탭을 표시합니다: 최근 재생, 최근 추가, 가장 많이 재생한 앨범과 잊고 있던 앨범, 그리고 재생 기록.",
    ),
    history: SharedString::new_static("재생 기록"),
    recently_played: SharedString::new_static("최근 재생"),
    recently_added: SharedString::new_static("최근 추가"),
    most_played: SharedString::new_static("가장 많이 재생"),
    last_90_days: SharedString::new_static("최근 90일"),
    forgotten: SharedString::new_static("잊고 있던 즐겨찾기"),
    empty: SharedString::new_static("음악을 재생하면 여기에 표시됩니다."),
    history_empty: SharedString::new_static("재생한 트랙이 여기에 표시됩니다."),
    today: SharedString::new_static("오늘"),
    yesterday: SharedString::new_static("어제"),
    date_format: SharedString::new_static("%Y. %-m. %-d."),
};

static IT: HomeStrings = HomeStrings {
    home: SharedString::new_static("Home"),
    home_desc: SharedString::new_static(
        "Mostra la scheda Home: album ascoltati di recente, aggiunti di recente, più ascoltati e dimenticati, e la cronologia di ascolto.",
    ),
    history: SharedString::new_static("Cronologia"),
    recently_played: SharedString::new_static("Ascoltati di recente"),
    recently_added: SharedString::new_static("Aggiunti di recente"),
    most_played: SharedString::new_static("Più ascoltati"),
    last_90_days: SharedString::new_static("Ultimi 90 giorni"),
    forgotten: SharedString::new_static("Preferiti dimenticati"),
    empty: SharedString::new_static("Riproduci un po' di musica e apparirà qui."),
    history_empty: SharedString::new_static("I brani che riproduci appariranno qui."),
    today: SharedString::new_static("Oggi"),
    yesterday: SharedString::new_static("Ieri"),
    date_format: SharedString::new_static("%d/%m/%Y"),
};

static CS: HomeStrings = HomeStrings {
    home: SharedString::new_static("Domů"),
    home_desc: SharedString::new_static(
        "Zobrazuje kartu Domů: naposledy přehrávaná, nedávno přidaná, nejpřehrávanější a zapomenutá alba a historii poslechu.",
    ),
    history: SharedString::new_static("Historie"),
    recently_played: SharedString::new_static("Naposledy přehrávané"),
    recently_added: SharedString::new_static("Nedávno přidané"),
    most_played: SharedString::new_static("Nejpřehrávanější"),
    last_90_days: SharedString::new_static("Posledních 90 dní"),
    forgotten: SharedString::new_static("Zapomenuté oblíbené"),
    empty: SharedString::new_static("Pusťte si hudbu a objeví se tady."),
    history_empty: SharedString::new_static("Tady se objeví přehrané skladby."),
    today: SharedString::new_static("Dnes"),
    yesterday: SharedString::new_static("Včera"),
    date_format: SharedString::new_static("%-d. %-m. %Y"),
};

static NL: HomeStrings = HomeStrings {
    home: SharedString::new_static("Start"),
    home_desc: SharedString::new_static(
        "Toont het tabblad Start: recent afgespeelde, recent toegevoegde, meest afgespeelde en vergeten albums, en je luistergeschiedenis.",
    ),
    history: SharedString::new_static("Geschiedenis"),
    recently_played: SharedString::new_static("Recent afgespeeld"),
    recently_added: SharedString::new_static("Recent toegevoegd"),
    most_played: SharedString::new_static("Meest afgespeeld"),
    last_90_days: SharedString::new_static("Afgelopen 90 dagen"),
    forgotten: SharedString::new_static("Vergeten favorieten"),
    empty: SharedString::new_static("Speel wat muziek af en het verschijnt hier."),
    history_empty: SharedString::new_static("Nummers die je afspeelt verschijnen hier."),
    today: SharedString::new_static("Vandaag"),
    yesterday: SharedString::new_static("Gisteren"),
    date_format: SharedString::new_static("%d-%m-%Y"),
};

static SV: HomeStrings = HomeStrings {
    home: SharedString::new_static("Hem"),
    home_desc: SharedString::new_static(
        "Visar fliken Hem: nyligen spelade, nyligen tillagda, mest spelade och bortglömda album samt din lyssningshistorik.",
    ),
    history: SharedString::new_static("Historik"),
    recently_played: SharedString::new_static("Nyligen spelade"),
    recently_added: SharedString::new_static("Nyligen tillagda"),
    most_played: SharedString::new_static("Mest spelade"),
    last_90_days: SharedString::new_static("Senaste 90 dagarna"),
    forgotten: SharedString::new_static("Bortglömda favoriter"),
    empty: SharedString::new_static("Spela lite musik så visas den här."),
    history_empty: SharedString::new_static("Låtar du spelar visas här."),
    today: SharedString::new_static("I dag"),
    yesterday: SharedString::new_static("I går"),
    date_format: SharedString::new_static("%Y-%m-%d"),
};

static HI: HomeStrings = HomeStrings {
    home: SharedString::new_static("होम"),
    home_desc: SharedString::new_static(
        "होम टैब दिखाता है: हाल में चलाए गए, हाल में जोड़े गए, सबसे ज़्यादा चलाए गए और भूले हुए एल्बम, साथ ही आपका सुनने का इतिहास।",
    ),
    history: SharedString::new_static("इतिहास"),
    recently_played: SharedString::new_static("हाल में चलाए गए"),
    recently_added: SharedString::new_static("हाल में जोड़े गए"),
    most_played: SharedString::new_static("सबसे ज़्यादा चलाए गए"),
    last_90_days: SharedString::new_static("पिछले 90 दिन"),
    forgotten: SharedString::new_static("भूले हुए पसंदीदा"),
    empty: SharedString::new_static("कुछ संगीत चलाएँ, वह यहाँ दिखेगा।"),
    history_empty: SharedString::new_static("आपके चलाए गए ट्रैक यहाँ दिखेंगे।"),
    today: SharedString::new_static("आज"),
    yesterday: SharedString::new_static("कल"),
    date_format: SharedString::new_static("%d/%m/%Y"),
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_date_format_names_the_day_the_month_and_the_year() {
        for &lang in Lang::all() {
            let format = for_lang(lang).date_format.as_ref();
            assert!(format.contains("%Y"), "{format}");
            assert!(format.contains("%d") || format.contains("%-d"), "{format}");
            assert!(
                ["%m", "%-m", "%B"].iter().any(|m| format.contains(m)),
                "{format}"
            );
        }
    }
}
