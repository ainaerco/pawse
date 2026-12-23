use gpui::SharedString;

use super::{Lang, active};

pub struct SpectrumStrings {
    pub title: SharedString,
    pub about: SharedString,
    pub show: SharedString,
    pub hide: SharedString,
    pub unavailable: SharedString,
    pub style: SharedString,
    pub style_desc: SharedString,
    pub style_cover: SharedString,
    pub style_silhouette: SharedString,
    pub style_zones: SharedString,
    pub style_analyzer: SharedString,
    pub style_bars: SharedString,
    pub style_led: SharedString,
    pub style_mirror: SharedString,
    pub style_rays: SharedString,
    pub style_circle: SharedString,
    pub color_by_frequency: SharedString,
    pub color_by_frequency_desc: SharedString,
    pub shade_by_level: SharedString,
    pub shade_by_level_desc: SharedString,
    pub edge_colors: SharedString,
    pub edge_colors_desc: SharedString,
    pub peak_caps: SharedString,
    pub peak_caps_desc: SharedString,
    pub beat_response: SharedString,
    pub beat_response_desc: SharedString,
    pub tilt: SharedString,
    pub tilt_desc: SharedString,
    pub tilt_off: SharedString,
    pub smoothing: SharedString,
    pub smoothing_desc: SharedString,
    pub smoothing_auto: SharedString,
    pub frame_rate: SharedString,
    pub frame_rate_desc: SharedString,
}

pub fn spectrum_strings() -> &'static SpectrumStrings {
    for_lang(active())
}

fn for_lang(lang: Lang) -> &'static SpectrumStrings {
    match lang {
        Lang::En => &EN,
        Lang::Es => &ES,
        Lang::Zh => &ZH,
        Lang::Pt => &PT,
        Lang::Ru => &RU,
        Lang::Ja => &JA,
        Lang::De => &DE,
        Lang::Fr => &FR,
        Lang::Ko => &KO,
        Lang::It => &IT,
        Lang::Tr => &TR,
        Lang::Pl => &PL,
        Lang::Nl => &NL,
        Lang::Uk => &UK,
        Lang::Vi => &VI,
        Lang::Id => &ID,
        Lang::Th => &TH,
        Lang::Cs => &CS,
        Lang::Sv => &SV,
        Lang::Hi => &HI,
    }
}

static EN: SpectrumStrings = SpectrumStrings {
    title: SharedString::new_static("Spectrum analyzer"),
    about: SharedString::new_static("The spectrum is drawn in Cover view."),
    show: SharedString::new_static("Show spectrum"),
    hide: SharedString::new_static("Hide spectrum"),
    unavailable: SharedString::new_static("The spectrum isn't available while casting to a device"),
    style: SharedString::new_static("Style"),
    style_desc: SharedString::new_static(
        "On the cover: a curve along the bottom edge of the cover. Silhouette: a curve across the whole width along the bottom edge. Zones: frequency zones and a scale. Analyzer: the full grid with zone levels. Bars, LED and Mirrored: columns under the cover. Rays: bars all around the cover. Circle: a circle of bars on the cover.",
    ),
    style_cover: SharedString::new_static("On the cover"),
    style_silhouette: SharedString::new_static("Silhouette"),
    style_zones: SharedString::new_static("Zones"),
    style_analyzer: SharedString::new_static("Analyzer"),
    style_bars: SharedString::new_static("Bars"),
    style_led: SharedString::new_static("LED"),
    style_mirror: SharedString::new_static("Mirrored"),
    style_rays: SharedString::new_static("Rays"),
    style_circle: SharedString::new_static("Circle"),
    color_by_frequency: SharedString::new_static("Colour by frequency"),
    color_by_frequency_desc: SharedString::new_static(
        "For bars and rings. On: the colours run from the bass to the treble. Off: from quiet to loud. They come from the cover while “Adapt theme to cover art” is on, else from the theme.",
    ),
    shade_by_level: SharedString::new_static("Exposure by level"),
    shade_by_level_desc: SharedString::new_static(
        "Quiet parts are dark and loud ones light up in their brightest, purest colour, as a gradient along each bar.",
    ),
    edge_colors: SharedString::new_static("Colours from the cover's edge"),
    edge_colors_desc: SharedString::new_static(
        "For Rays and Circle, in place of the other colours. Each bar takes the colour of the cover's edge it points at. “Exposure by level” works with it too.",
    ),
    peak_caps: SharedString::new_static("Peak caps"),
    peak_caps_desc: SharedString::new_static(
        "Marks above the bars that hold the highest level for a moment, then fall. For Bars, LED, Rays and Circle.",
    ),
    beat_response: SharedString::new_static("Beat response"),
    beat_response_desc: SharedString::new_static(
        "Kicks and bass hits give a gentle pulse of light. For every style except Analyzer. Stays off while the system is set to reduce motion.",
    ),
    tilt: SharedString::new_static("Tilt"),
    tilt_desc: SharedString::new_static(
        "Lifts the highs around 1 kHz by this many dB per octave, so a balanced mix looks level. Mixing analyzers use 4.5; Off shows the spectrum as it is.",
    ),
    tilt_off: SharedString::new_static("Off"),
    smoothing: SharedString::new_static("Smoothing"),
    smoothing_desc: SharedString::new_static(
        "How wide a slice of the spectrum each point averages, in octaves. Auto uses 1/3 for On the cover and Silhouette and 1/6 for the other styles.",
    ),
    smoothing_auto: SharedString::new_static("Auto"),
    frame_rate: SharedString::new_static("Frame rate"),
    frame_rate_desc: SharedString::new_static(
        "60 frames per second (recommended) move smoothly. 120 only help on a 120 Hz screen and double the load on the processor and the battery; 30 halve it.",
    ),
};

static RU: SpectrumStrings = SpectrumStrings {
    title: SharedString::new_static("Анализатор звука"),
    about: SharedString::new_static("Спектр рисуется в режиме обложки."),
    show: SharedString::new_static("Показать спектр"),
    hide: SharedString::new_static("Скрыть спектр"),
    unavailable: SharedString::new_static("Спектр недоступен во время трансляции на устройство"),
    style: SharedString::new_static("Стиль"),
    style_desc: SharedString::new_static(
        "На обложке — кривая по нижнему краю обложки. Силуэт — кривая во всю ширину по нижнему краю. Зоны — частотные зоны и шкала. Анализатор — полная сетка с уровнями зон. Столбики, LED и Зеркало — столбцы под обложкой. Лучи — столбики вокруг обложки. Круг — круг из столбиков на обложке.",
    ),
    style_cover: SharedString::new_static("На обложке"),
    style_silhouette: SharedString::new_static("Силуэт"),
    style_zones: SharedString::new_static("Зоны"),
    style_analyzer: SharedString::new_static("Анализатор"),
    style_bars: SharedString::new_static("Столбики"),
    style_led: SharedString::new_static("LED"),
    style_mirror: SharedString::new_static("Зеркало"),
    style_rays: SharedString::new_static("Лучи"),
    style_circle: SharedString::new_static("Круг"),
    color_by_frequency: SharedString::new_static("Цвет по частоте"),
    color_by_frequency_desc: SharedString::new_static(
        "Для столбиков и колец. Включено — цвета идут от низких частот к высоким. Выключено — от тихого к громкому. Цвета берутся из обложки, если включено «Тема под обложку», иначе из темы.",
    ),
    shade_by_level: SharedString::new_static("Экспозиция по уровню"),
    shade_by_level_desc: SharedString::new_static(
        "Тихое затемнено, громкое разгорается до самого яркого и чистого оттенка своего цвета — градиентом вдоль каждого столбика.",
    ),
    edge_colors: SharedString::new_static("Цвета с края обложки"),
    edge_colors_desc: SharedString::new_static(
        "Для стилей «Лучи» и «Круг», вместо других цветов. Каждый столбик берёт цвет того места на краю обложки, куда он направлен. «Экспозиция по уровню» работает и здесь.",
    ),
    peak_caps: SharedString::new_static("Метки пиков"),
    peak_caps_desc: SharedString::new_static(
        "Метки над столбиками, которые ненадолго удерживают максимум и затем падают. Для стилей «Столбики», LED, «Лучи» и «Круг».",
    ),
    beat_response: SharedString::new_static("Отклик на удары"),
    beat_response_desc: SharedString::new_static(
        "Удары бочки и баса дают мягкую вспышку света. Для всех стилей, кроме «Анализатора». Не работает, если в системе включено уменьшение движения.",
    ),
    tilt: SharedString::new_static("Наклон"),
    tilt_desc: SharedString::new_static(
        "Поднимает верха вокруг 1 кГц на столько дБ на октаву, чтобы сбалансированный микс выглядел ровным. В анализаторах для сведения ставят 4.5; «Выкл» показывает спектр как есть.",
    ),
    tilt_off: SharedString::new_static("Выкл"),
    smoothing: SharedString::new_static("Сглаживание"),
    smoothing_desc: SharedString::new_static(
        "Какую долю октавы усредняет каждая точка спектра. «Авто» — 1/3 для стилей «На обложке» и «Силуэт», 1/6 для остальных.",
    ),
    smoothing_auto: SharedString::new_static("Авто"),
    frame_rate: SharedString::new_static("Частота кадров"),
    frame_rate_desc: SharedString::new_static(
        "60 кадров в секунду (рекомендуется) — плавно. 120 помогают только на экране 120 Гц и вдвое повышают нагрузку на процессор и батарею; 30 — вдвое её снижают.",
    ),
};

static UK: SpectrumStrings = SpectrumStrings {
    title: SharedString::new_static("Аналізатор звуку"),
    about: SharedString::new_static("Спектр малюється в режимі обкладинки."),
    show: SharedString::new_static("Показати спектр"),
    hide: SharedString::new_static("Сховати спектр"),
    unavailable: SharedString::new_static("Спектр недоступний під час трансляції на пристрій"),
    style: SharedString::new_static("Стиль"),
    style_desc: SharedString::new_static(
        "На обкладинці — крива вздовж нижнього краю обкладинки. Силует — крива на всю ширину вздовж нижнього краю. Зони — частотні зони та шкала. Аналізатор — повна сітка з рівнями зон. Стовпчики, LED і Дзеркало — стовпці під обкладинкою. Промені — стовпчики навколо обкладинки. Коло — коло зі стовпчиків на обкладинці.",
    ),
    style_cover: SharedString::new_static("На обкладинці"),
    style_silhouette: SharedString::new_static("Силует"),
    style_zones: SharedString::new_static("Зони"),
    style_analyzer: SharedString::new_static("Аналізатор"),
    style_bars: SharedString::new_static("Стовпчики"),
    style_led: SharedString::new_static("LED"),
    style_mirror: SharedString::new_static("Дзеркало"),
    style_rays: SharedString::new_static("Промені"),
    style_circle: SharedString::new_static("Коло"),
    color_by_frequency: SharedString::new_static("Колір за частотою"),
    color_by_frequency_desc: SharedString::new_static(
        "Для стовпчиків і кілець. Увімкнено — кольори йдуть від низьких частот до високих. Вимкнено — від тихого до гучного. Кольори беруться з обкладинки, якщо увімкнено «Тема за обкладинкою», інакше з теми.",
    ),
    shade_by_level: SharedString::new_static("Експозиція за рівнем"),
    shade_by_level_desc: SharedString::new_static(
        "Тихе затемнене, гучне розгоряється до найяскравішого й найчистішого відтінку свого кольору — градієнтом уздовж кожного стовпчика.",
    ),
    edge_colors: SharedString::new_static("Кольори з краю обкладинки"),
    edge_colors_desc: SharedString::new_static(
        "Для стилів «Промені» та «Коло», замість інших кольорів. Кожен стовпчик бере колір того місця на краю обкладинки, куди він спрямований. «Експозиція за рівнем» працює і тут.",
    ),
    peak_caps: SharedString::new_static("Позначки піків"),
    peak_caps_desc: SharedString::new_static(
        "Позначки над стовпчиками, що ненадовго утримують максимум, а потім падають. Для стилів «Стовпчики», LED, «Промені» та «Коло».",
    ),
    beat_response: SharedString::new_static("Відгук на удари"),
    beat_response_desc: SharedString::new_static(
        "Удари бочки й баса дають м'який спалах світла. Для всіх стилів, крім «Аналізатора». Не працює, якщо в системі ввімкнено зменшення руху.",
    ),
    tilt: SharedString::new_static("Нахил"),
    tilt_desc: SharedString::new_static(
        "Піднімає верхні частоти навколо 1 кГц на стільки дБ на октаву, щоб збалансований мікс виглядав рівним. В аналізаторах для зведення ставлять 4.5; «Вимк.» показує спектр як є.",
    ),
    tilt_off: SharedString::new_static("Вимк."),
    smoothing: SharedString::new_static("Згладжування"),
    smoothing_desc: SharedString::new_static(
        "Яку частку октави усереднює кожна точка спектра. «Авто» — 1/3 для стилів «На обкладинці» та «Силует», 1/6 для решти.",
    ),
    smoothing_auto: SharedString::new_static("Авто"),
    frame_rate: SharedString::new_static("Частота кадрів"),
    frame_rate_desc: SharedString::new_static(
        "60 кадрів на секунду (рекомендовано) — плавно. 120 допомагають лише на екрані 120 Гц і вдвічі підвищують навантаження на процесор і батарею; 30 — удвічі його знижують.",
    ),
};

static DE: SpectrumStrings = SpectrumStrings {
    title: SharedString::new_static("Spektrumanalysator"),
    about: SharedString::new_static("Das Spektrum erscheint in der Cover-Ansicht."),
    show: SharedString::new_static("Spektrum einblenden"),
    hide: SharedString::new_static("Spektrum ausblenden"),
    unavailable: SharedString::new_static(
        "Das Spektrum ist beim Übertragen auf ein Gerät nicht verfügbar",
    ),
    style: SharedString::new_static("Stil"),
    style_desc: SharedString::new_static(
        "Auf dem Cover: eine Kurve am unteren Rand des Covers. Silhouette: eine Kurve über die ganze Breite am unteren Rand. Zonen: Frequenzzonen und eine Skala. Analysator: das volle Raster mit den Pegeln der Zonen. Balken, LED und Gespiegelt: Säulen unter dem Cover. Strahlen: Balken rund um das Cover. Kreis: ein Kreis aus Balken auf dem Cover.",
    ),
    style_cover: SharedString::new_static("Auf dem Cover"),
    style_silhouette: SharedString::new_static("Silhouette"),
    style_zones: SharedString::new_static("Zonen"),
    style_analyzer: SharedString::new_static("Analysator"),
    style_bars: SharedString::new_static("Balken"),
    style_led: SharedString::new_static("LED"),
    style_mirror: SharedString::new_static("Gespiegelt"),
    style_rays: SharedString::new_static("Strahlen"),
    style_circle: SharedString::new_static("Kreis"),
    color_by_frequency: SharedString::new_static("Farbe nach Frequenz"),
    color_by_frequency_desc: SharedString::new_static(
        "Für Balken und Ringe. An: Die Farben verlaufen von den Bässen zu den Höhen. Aus: von leise zu laut. Ist „Theme an Cover anpassen“ an, stammen sie vom Cover, sonst aus dem Design.",
    ),
    shade_by_level: SharedString::new_static("Belichtung nach Pegel"),
    shade_by_level_desc: SharedString::new_static(
        "Leises ist dunkel, Lautes leuchtet in seiner hellsten, reinsten Farbe, als Verlauf entlang jedes Balkens.",
    ),
    edge_colors: SharedString::new_static("Farben vom Rand des Covers"),
    edge_colors_desc: SharedString::new_static(
        "Für Strahlen und Kreis, anstelle der anderen Farben. Jeder Balken nimmt die Farbe der Stelle am Rand des Covers an, auf die er zeigt. „Belichtung nach Pegel“ wirkt auch hier.",
    ),
    peak_caps: SharedString::new_static("Spitzenmarken"),
    peak_caps_desc: SharedString::new_static(
        "Marken über den Balken, die den höchsten Pegel kurz halten und dann fallen. Für Balken, LED, Strahlen und Kreis.",
    ),
    beat_response: SharedString::new_static("Reaktion auf Schläge"),
    beat_response_desc: SharedString::new_static(
        "Kick- und Bassschläge lassen das Bild sanft aufleuchten. Für alle Stile außer Analysator. Bleibt aus, solange im System Bewegungen reduziert werden.",
    ),
    tilt: SharedString::new_static("Neigung"),
    tilt_desc: SharedString::new_static(
        "Hebt die Höhen um 1 kHz um so viele dB pro Oktave an, dass ein ausgewogener Mix gerade aussieht. Analysatoren fürs Mischen nutzen 4.5; „Aus“ zeigt das Spektrum unverändert.",
    ),
    tilt_off: SharedString::new_static("Aus"),
    smoothing: SharedString::new_static("Glättung"),
    smoothing_desc: SharedString::new_static(
        "Über welchen Ausschnitt des Spektrums jeder Punkt mittelt, in Oktaven. „Auto“ nimmt 1/3 für „Auf dem Cover“ und „Silhouette“ und 1/6 für die übrigen Stile.",
    ),
    smoothing_auto: SharedString::new_static("Auto"),
    frame_rate: SharedString::new_static("Bildrate"),
    frame_rate_desc: SharedString::new_static(
        "60 Bilder pro Sekunde (empfohlen) laufen flüssig. 120 helfen nur auf einem 120-Hz-Bildschirm und verdoppeln die Last für Prozessor und Akku; 30 halbieren sie.",
    ),
};

static FR: SpectrumStrings = SpectrumStrings {
    title: SharedString::new_static("Analyseur de spectre"),
    about: SharedString::new_static("Le spectre s'affiche dans la vue pochette."),
    show: SharedString::new_static("Afficher le spectre"),
    hide: SharedString::new_static("Masquer le spectre"),
    unavailable: SharedString::new_static(
        "Le spectre n'est pas disponible pendant la diffusion vers un appareil",
    ),
    style: SharedString::new_static("Style"),
    style_desc: SharedString::new_static(
        "Sur la pochette : une courbe le long du bord inférieur de la pochette. Silhouette : une courbe sur toute la largeur, le long du bord inférieur. Zones : les zones de fréquences et une échelle. Analyseur : la grille complète avec le niveau des zones. Barres, LED et Miroir : des colonnes sous la pochette. Rayons : des barres tout autour de la pochette. Cercle : un cercle de barres sur la pochette.",
    ),
    style_cover: SharedString::new_static("Sur la pochette"),
    style_silhouette: SharedString::new_static("Silhouette"),
    style_zones: SharedString::new_static("Zones"),
    style_analyzer: SharedString::new_static("Analyseur"),
    style_bars: SharedString::new_static("Barres"),
    style_led: SharedString::new_static("LED"),
    style_mirror: SharedString::new_static("Miroir"),
    style_rays: SharedString::new_static("Rayons"),
    style_circle: SharedString::new_static("Cercle"),
    color_by_frequency: SharedString::new_static("Couleur selon la fréquence"),
    color_by_frequency_desc: SharedString::new_static(
        "Pour les barres et les anneaux. Activé : les couleurs vont des graves aux aigus. Désactivé : du faible au fort. Elles viennent de la pochette si « Thème d'après la pochette » est activé, sinon du thème.",
    ),
    shade_by_level: SharedString::new_static("Exposition selon le niveau"),
    shade_by_level_desc: SharedString::new_static(
        "Les sons faibles sont sombres, les forts s’illuminent dans leur couleur la plus vive et la plus pure, en dégradé le long de chaque barre.",
    ),
    edge_colors: SharedString::new_static("Couleurs du bord de la pochette"),
    edge_colors_desc: SharedString::new_static(
        "Pour Rayons et Cercle, à la place des autres couleurs. Chaque barre prend la couleur du bord de la pochette vers lequel elle pointe. « Exposition selon le niveau » fonctionne aussi ici.",
    ),
    peak_caps: SharedString::new_static("Repères de crête"),
    peak_caps_desc: SharedString::new_static(
        "Repères au-dessus des barres qui retiennent un instant le niveau maximal, puis retombent. Pour Barres, LED, Rayons et Cercle.",
    ),
    beat_response: SharedString::new_static("Réaction aux battements"),
    beat_response_desc: SharedString::new_static(
        "Les coups de grosse caisse et de basse donnent une douce pulsation de lumière. Pour tous les styles sauf Analyseur. Reste inactive tant que le système réduit les animations.",
    ),
    tilt: SharedString::new_static("Inclinaison"),
    tilt_desc: SharedString::new_static(
        "Relève les aigus autour de 1 kHz d'autant de dB par octave, pour qu'un mix équilibré paraisse plat. Les analyseurs de mixage utilisent 4.5 ; « Aucune » montre le spectre tel quel.",
    ),
    tilt_off: SharedString::new_static("Aucune"),
    smoothing: SharedString::new_static("Lissage"),
    smoothing_desc: SharedString::new_static(
        "Largeur de la portion du spectre que chaque point moyenne, en octaves. « Auto » utilise 1/3 pour « Sur la pochette » et « Silhouette », et 1/6 pour les autres styles.",
    ),
    smoothing_auto: SharedString::new_static("Auto"),
    frame_rate: SharedString::new_static("Fréquence d'images"),
    frame_rate_desc: SharedString::new_static(
        "60 images par seconde (recommandé) sont fluides. 120 ne servent que sur un écran 120 Hz et doublent la charge du processeur et de la batterie ; 30 la divisent par deux.",
    ),
};

static ES: SpectrumStrings = SpectrumStrings {
    title: SharedString::new_static("Analizador de espectro"),
    about: SharedString::new_static("El espectro se dibuja en la vista de portada."),
    show: SharedString::new_static("Mostrar espectro"),
    hide: SharedString::new_static("Ocultar espectro"),
    unavailable: SharedString::new_static(
        "El espectro no está disponible mientras se transmite a un dispositivo",
    ),
    style: SharedString::new_static("Estilo"),
    style_desc: SharedString::new_static(
        "Sobre la portada: una curva a lo largo del borde inferior de la portada. Silueta: una curva a todo lo ancho, a lo largo del borde inferior. Zonas: zonas de frecuencia y una escala. Analizador: la cuadrícula completa con el nivel de cada zona. Barras, LED y Espejo: columnas bajo la portada. Rayos: barras alrededor de la portada. Círculo: un círculo de barras sobre la portada.",
    ),
    style_cover: SharedString::new_static("Sobre la portada"),
    style_silhouette: SharedString::new_static("Silueta"),
    style_zones: SharedString::new_static("Zonas"),
    style_analyzer: SharedString::new_static("Analizador"),
    style_bars: SharedString::new_static("Barras"),
    style_led: SharedString::new_static("LED"),
    style_mirror: SharedString::new_static("Espejo"),
    style_rays: SharedString::new_static("Rayos"),
    style_circle: SharedString::new_static("Círculo"),
    color_by_frequency: SharedString::new_static("Color según la frecuencia"),
    color_by_frequency_desc: SharedString::new_static(
        "Para barras y anillos. Activado: los colores van de los graves a los agudos. Desactivado: de lo suave a lo fuerte. Salen de la portada si «Tema según la portada» está activado; si no, del tema.",
    ),
    shade_by_level: SharedString::new_static("Exposición según el nivel"),
    shade_by_level_desc: SharedString::new_static(
        "Lo suave queda oscuro y lo fuerte se enciende en su color más brillante y puro, en degradado a lo largo de cada barra.",
    ),
    edge_colors: SharedString::new_static("Colores del borde de la portada"),
    edge_colors_desc: SharedString::new_static(
        "Para Rayos y Círculo, en lugar de los otros colores. Cada barra toma el color del borde de la portada hacia el que apunta. «Exposición según el nivel» también funciona aquí.",
    ),
    peak_caps: SharedString::new_static("Marcas de pico"),
    peak_caps_desc: SharedString::new_static(
        "Marcas sobre las barras que retienen un momento el nivel máximo y luego caen. Para Barras, LED, Rayos y Círculo.",
    ),
    beat_response: SharedString::new_static("Respuesta al ritmo"),
    beat_response_desc: SharedString::new_static(
        "Los golpes de bombo y de bajo dan un suave pulso de luz. Para todos los estilos salvo Analizador. No actúa mientras el sistema tenga activada la reducción de movimiento.",
    ),
    tilt: SharedString::new_static("Inclinación"),
    tilt_desc: SharedString::new_static(
        "Realza los agudos alrededor de 1 kHz tantos dB por octava para que una mezcla equilibrada se vea plana. Los analizadores de mezcla usan 4.5; «No» muestra el espectro tal cual.",
    ),
    tilt_off: SharedString::new_static("No"),
    smoothing: SharedString::new_static("Suavizado"),
    smoothing_desc: SharedString::new_static(
        "Qué parte del espectro promedia cada punto, en octavas. «Auto» usa 1/3 para «Sobre la portada» y «Silueta», y 1/6 para los demás estilos.",
    ),
    smoothing_auto: SharedString::new_static("Auto"),
    frame_rate: SharedString::new_static("Fotogramas por segundo"),
    frame_rate_desc: SharedString::new_static(
        "60 fotogramas por segundo (recomendado) se ven fluidos. 120 solo ayudan en una pantalla de 120 Hz y duplican la carga del procesador y de la batería; 30 la reducen a la mitad.",
    ),
};

static PT: SpectrumStrings = SpectrumStrings {
    title: SharedString::new_static("Analisador de espectro"),
    about: SharedString::new_static("O espectro aparece na visualização da capa."),
    show: SharedString::new_static("Mostrar espectro"),
    hide: SharedString::new_static("Ocultar espectro"),
    unavailable: SharedString::new_static(
        "O espectro não fica disponível durante a transmissão para um dispositivo",
    ),
    style: SharedString::new_static("Estilo"),
    style_desc: SharedString::new_static(
        "Na capa: uma curva ao longo da borda inferior da capa. Silhueta: uma curva em toda a largura, ao longo da borda inferior. Zonas: zonas de frequência e uma escala. Analisador: a grade completa com o nível de cada zona. Barras, LED e Espelho: colunas abaixo da capa. Raios: barras ao redor da capa. Círculo: um círculo de barras sobre a capa.",
    ),
    style_cover: SharedString::new_static("Na capa"),
    style_silhouette: SharedString::new_static("Silhueta"),
    style_zones: SharedString::new_static("Zonas"),
    style_analyzer: SharedString::new_static("Analisador"),
    style_bars: SharedString::new_static("Barras"),
    style_led: SharedString::new_static("LED"),
    style_mirror: SharedString::new_static("Espelho"),
    style_rays: SharedString::new_static("Raios"),
    style_circle: SharedString::new_static("Círculo"),
    color_by_frequency: SharedString::new_static("Cor por frequência"),
    color_by_frequency_desc: SharedString::new_static(
        "Para barras e anéis. Ligado: as cores vão dos graves aos agudos. Desligado: do fraco ao forte. Vêm da capa com “Tema conforme a capa” ligado; caso contrário, do tema.",
    ),
    shade_by_level: SharedString::new_static("Exposição por nível"),
    shade_by_level_desc: SharedString::new_static(
        "O que é baixo fica escuro e o que é alto se acende na sua cor mais viva e pura, em degradê ao longo de cada barra.",
    ),
    edge_colors: SharedString::new_static("Cores da borda da capa"),
    edge_colors_desc: SharedString::new_static(
        "Para Raios e Círculo, no lugar das outras cores. Cada barra usa a cor da borda da capa para onde aponta. “Exposição por nível” também funciona aqui.",
    ),
    peak_caps: SharedString::new_static("Marcas de pico"),
    peak_caps_desc: SharedString::new_static(
        "Marcas acima das barras que seguram o nível máximo por um instante e depois caem. Para Barras, LED, Raios e Círculo.",
    ),
    beat_response: SharedString::new_static("Resposta à batida"),
    beat_response_desc: SharedString::new_static(
        "Batidas de bumbo e de baixo dão um pulso suave de luz. Para todos os estilos, exceto Analisador. Fica desativada enquanto o sistema estiver configurado para reduzir movimento.",
    ),
    tilt: SharedString::new_static("Inclinação"),
    tilt_desc: SharedString::new_static(
        "Realça os agudos em torno de 1 kHz em tantos dB por oitava, para que uma mixagem equilibrada pareça plana. Analisadores de mixagem usam 4.5; \"Não\" mostra o espectro como ele é.",
    ),
    tilt_off: SharedString::new_static("Não"),
    smoothing: SharedString::new_static("Suavização"),
    smoothing_desc: SharedString::new_static(
        "Que parte do espectro cada ponto calcula a média, em oitavas. \"Auto\" usa 1/3 para \"Na capa\" e \"Silhueta\" e 1/6 para os outros estilos.",
    ),
    smoothing_auto: SharedString::new_static("Auto"),
    frame_rate: SharedString::new_static("Taxa de quadros"),
    frame_rate_desc: SharedString::new_static(
        "60 quadros por segundo (recomendado) são fluidos. 120 só ajudam numa tela de 120 Hz e dobram a carga no processador e na bateria; 30 a reduzem pela metade.",
    ),
};

static IT: SpectrumStrings = SpectrumStrings {
    title: SharedString::new_static("Analizzatore di spettro"),
    about: SharedString::new_static("Lo spettro viene disegnato nella vista copertina."),
    show: SharedString::new_static("Mostra lo spettro"),
    hide: SharedString::new_static("Nascondi lo spettro"),
    unavailable: SharedString::new_static(
        "Lo spettro non è disponibile durante la trasmissione a un dispositivo",
    ),
    style: SharedString::new_static("Stile"),
    style_desc: SharedString::new_static(
        "Sulla copertina: una curva lungo il bordo inferiore della copertina. Silhouette: una curva su tutta la larghezza, lungo il bordo inferiore. Zone: le zone di frequenza e una scala. Analizzatore: la griglia completa con il livello delle zone. Barre, LED e Specchio: colonne sotto la copertina. Raggi: barre tutto intorno alla copertina. Cerchio: un cerchio di barre sulla copertina.",
    ),
    style_cover: SharedString::new_static("Sulla copertina"),
    style_silhouette: SharedString::new_static("Silhouette"),
    style_zones: SharedString::new_static("Zone"),
    style_analyzer: SharedString::new_static("Analizzatore"),
    style_bars: SharedString::new_static("Barre"),
    style_led: SharedString::new_static("LED"),
    style_mirror: SharedString::new_static("Specchio"),
    style_rays: SharedString::new_static("Raggi"),
    style_circle: SharedString::new_static("Cerchio"),
    color_by_frequency: SharedString::new_static("Colore in base alla frequenza"),
    color_by_frequency_desc: SharedString::new_static(
        "Per barre e anelli. Attivo: i colori vanno dai bassi agli acuti. Disattivo: dal piano al forte. Vengono dalla copertina se «Tema in base alla copertina» è attivo, altrimenti dal tema.",
    ),
    shade_by_level: SharedString::new_static("Esposizione in base al livello"),
    shade_by_level_desc: SharedString::new_static(
        "I suoni deboli sono scuri e quelli forti si accendono nel loro colore più brillante e puro, in sfumatura lungo ogni barra.",
    ),
    edge_colors: SharedString::new_static("Colori dal bordo della copertina"),
    edge_colors_desc: SharedString::new_static(
        "Per Raggi e Cerchio, al posto degli altri colori. Ogni barra prende il colore del bordo della copertina verso cui punta. “Esposizione in base al livello” funziona anche qui.",
    ),
    peak_caps: SharedString::new_static("Indicatori di picco"),
    peak_caps_desc: SharedString::new_static(
        "Segni sopra le barre che trattengono per un attimo il livello massimo e poi scendono. Per Barre, LED, Raggi e Cerchio.",
    ),
    beat_response: SharedString::new_static("Risposta ai colpi"),
    beat_response_desc: SharedString::new_static(
        "I colpi di cassa e di basso danno un leggero impulso di luce. Per tutti gli stili tranne Analizzatore. Resta spenta finché il sistema riduce il movimento.",
    ),
    tilt: SharedString::new_static("Inclinazione"),
    tilt_desc: SharedString::new_static(
        "Alza gli acuti intorno a 1 kHz di tanti dB per ottava, così un mix equilibrato appare piatto. Gli analizzatori da mixaggio usano 4.5; «No» mostra lo spettro così com'è.",
    ),
    tilt_off: SharedString::new_static("No"),
    smoothing: SharedString::new_static("Smussatura"),
    smoothing_desc: SharedString::new_static(
        "Quanta parte dello spettro media ogni punto, in ottave. «Auto» usa 1/3 per «Sulla copertina» e «Silhouette» e 1/6 per gli altri stili.",
    ),
    smoothing_auto: SharedString::new_static("Auto"),
    frame_rate: SharedString::new_static("Frequenza dei fotogrammi"),
    frame_rate_desc: SharedString::new_static(
        "60 fotogrammi al secondo (consigliato) sono fluidi. 120 servono solo su uno schermo a 120 Hz e raddoppiano il carico su processore e batteria; 30 lo dimezzano.",
    ),
};

static NL: SpectrumStrings = SpectrumStrings {
    title: SharedString::new_static("Spectrumanalyse"),
    about: SharedString::new_static("Het spectrum verschijnt in de hoesweergave."),
    show: SharedString::new_static("Spectrum tonen"),
    hide: SharedString::new_static("Spectrum verbergen"),
    unavailable: SharedString::new_static(
        "Het spectrum is niet beschikbaar tijdens casten naar een apparaat",
    ),
    style: SharedString::new_static("Stijl"),
    style_desc: SharedString::new_static(
        "Op de hoes: een curve langs de onderrand van de hoes. Silhouet: een curve over de hele breedte langs de onderrand. Zones: frequentiezones en een schaal. Analyse: het volledige raster met het niveau per zone. Balken, LED en Gespiegeld: kolommen onder de hoes. Stralen: balken rondom de hoes. Cirkel: een cirkel van balken op de hoes.",
    ),
    style_cover: SharedString::new_static("Op de hoes"),
    style_silhouette: SharedString::new_static("Silhouet"),
    style_zones: SharedString::new_static("Zones"),
    style_analyzer: SharedString::new_static("Analyse"),
    style_bars: SharedString::new_static("Balken"),
    style_led: SharedString::new_static("LED"),
    style_mirror: SharedString::new_static("Gespiegeld"),
    style_rays: SharedString::new_static("Stralen"),
    style_circle: SharedString::new_static("Cirkel"),
    color_by_frequency: SharedString::new_static("Kleur op frequentie"),
    color_by_frequency_desc: SharedString::new_static(
        "Voor balken en ringen. Aan: de kleuren lopen van laag naar hoog. Uit: van zacht naar hard. Staat ‘Thema volgt de hoes’ aan, dan komen ze van de hoes, anders uit het thema.",
    ),
    shade_by_level: SharedString::new_static("Belichting op niveau"),
    shade_by_level_desc: SharedString::new_static(
        "Zacht is donker en luid licht op in zijn helderste, zuiverste kleur, als verloop langs elke balk.",
    ),
    edge_colors: SharedString::new_static("Kleuren van de rand van de hoes"),
    edge_colors_desc: SharedString::new_static(
        "Voor Stralen en Cirkel, in plaats van de andere kleuren. Elke balk krijgt de kleur van de rand van de hoes waar hij naar wijst. ‘Belichting op niveau’ werkt hier ook.",
    ),
    peak_caps: SharedString::new_static("Piekmarkeringen"),
    peak_caps_desc: SharedString::new_static(
        "Markeringen boven de balken die het hoogste niveau even vasthouden en dan zakken. Voor Balken, LED, Stralen en Cirkel.",
    ),
    beat_response: SharedString::new_static("Reactie op de beat"),
    beat_response_desc: SharedString::new_static(
        "Slagen van de kick en de bas geven een zachte lichtpuls. Voor alle stijlen behalve Analyse. Blijft uit zolang het systeem beweging vermindert.",
    ),
    tilt: SharedString::new_static("Helling"),
    tilt_desc: SharedString::new_static(
        "Tilt de hoge tonen rond 1 kHz zoveel dB per octaaf op dat een gebalanceerde mix vlak oogt. Analysers voor mixen gebruiken 4.5; ‘Uit’ toont het spectrum zoals het is.",
    ),
    tilt_off: SharedString::new_static("Uit"),
    smoothing: SharedString::new_static("Afvlakking"),
    smoothing_desc: SharedString::new_static(
        "Hoe breed het stuk spectrum is waarover elk punt middelt, in octaven. ‘Auto’ gebruikt 1/3 voor ‘Op de hoes’ en ‘Silhouet’ en 1/6 voor de andere stijlen.",
    ),
    smoothing_auto: SharedString::new_static("Auto"),
    frame_rate: SharedString::new_static("Beeldsnelheid"),
    frame_rate_desc: SharedString::new_static(
        "60 beelden per seconde (aanbevolen) lopen vloeiend. 120 helpen alleen op een 120Hz-scherm en verdubbelen de belasting van processor en batterij; 30 halveren die.",
    ),
};

static SV: SpectrumStrings = SpectrumStrings {
    title: SharedString::new_static("Spektrumanalys"),
    about: SharedString::new_static("Spektrumet visas i omslagsvyn."),
    show: SharedString::new_static("Visa spektrum"),
    hide: SharedString::new_static("Dölj spektrum"),
    unavailable: SharedString::new_static(
        "Spektrumet är inte tillgängligt när du castar till en enhet",
    ),
    style: SharedString::new_static("Stil"),
    style_desc: SharedString::new_static(
        "På omslaget: en kurva längs omslagets nederkant. Siluett: en kurva över hela bredden längs nederkanten. Zoner: frekvenszoner och en skala. Analys: hela rutnätet med nivån för varje zon. Staplar, LED och Speglad: staplar under omslaget. Strålar: staplar runt omslaget. Cirkel: en cirkel av staplar på omslaget.",
    ),
    style_cover: SharedString::new_static("På omslaget"),
    style_silhouette: SharedString::new_static("Siluett"),
    style_zones: SharedString::new_static("Zoner"),
    style_analyzer: SharedString::new_static("Analys"),
    style_bars: SharedString::new_static("Staplar"),
    style_led: SharedString::new_static("LED"),
    style_mirror: SharedString::new_static("Speglad"),
    style_rays: SharedString::new_static("Strålar"),
    style_circle: SharedString::new_static("Cirkel"),
    color_by_frequency: SharedString::new_static("Färg efter frekvens"),
    color_by_frequency_desc: SharedString::new_static(
        "För staplar och ringar. På: färgerna går från bas till diskant. Av: från tyst till starkt. De kommer från omslaget när ”Tema efter omslaget” är på, annars från temat.",
    ),
    shade_by_level: SharedString::new_static("Exponering efter nivå"),
    shade_by_level_desc: SharedString::new_static(
        "Svaga delar är mörka och starka lyser upp i sin klaraste, renaste färg, som en övertoning längs varje stapel.",
    ),
    edge_colors: SharedString::new_static("Färger från omslagets kant"),
    edge_colors_desc: SharedString::new_static(
        "För Strålar och Cirkel, i stället för de andra färgerna. Varje stapel får färgen på den del av omslagets kant som den pekar mot. ”Exponering efter nivå” fungerar även här.",
    ),
    peak_caps: SharedString::new_static("Toppmarkeringar"),
    peak_caps_desc: SharedString::new_static(
        "Markeringar ovanför staplarna som håller kvar den högsta nivån ett ögonblick och sedan faller. För Staplar, LED, Strålar och Cirkel.",
    ),
    beat_response: SharedString::new_static("Taktrespons"),
    beat_response_desc: SharedString::new_static(
        "Slag från bastrumma och bas ger en mjuk ljuspuls. För alla stilar utom Analys. Förblir av medan systemet är inställt på minskad rörelse.",
    ),
    tilt: SharedString::new_static("Lutning"),
    tilt_desc: SharedString::new_static(
        "Lyfter diskanten runt 1 kHz med så många dB per oktav att en balanserad mix ser jämn ut. Analysatorer för mixning använder 4.5; ”Av” visar spektrumet som det är.",
    ),
    tilt_off: SharedString::new_static("Av"),
    smoothing: SharedString::new_static("Utjämning"),
    smoothing_desc: SharedString::new_static(
        "Hur bred del av spektrumet varje punkt tar medelvärdet av, i oktaver. ”Auto” använder 1/3 för ”På omslaget” och ”Siluett” och 1/6 för övriga stilar.",
    ),
    smoothing_auto: SharedString::new_static("Auto"),
    frame_rate: SharedString::new_static("Bildfrekvens"),
    frame_rate_desc: SharedString::new_static(
        "60 bilder per sekund (rekommenderas) är mjukt. 120 hjälper bara på en 120 Hz-skärm och fördubblar belastningen på processorn och batteriet; 30 halverar den.",
    ),
};

static PL: SpectrumStrings = SpectrumStrings {
    title: SharedString::new_static("Analizator widma"),
    about: SharedString::new_static("Widmo jest rysowane w widoku okładki."),
    show: SharedString::new_static("Pokaż widmo"),
    hide: SharedString::new_static("Ukryj widmo"),
    unavailable: SharedString::new_static(
        "Widmo jest niedostępne podczas przesyłania na urządzenie",
    ),
    style: SharedString::new_static("Styl"),
    style_desc: SharedString::new_static(
        "Na okładce: krzywa wzdłuż dolnej krawędzi okładki. Sylwetka: krzywa na całą szerokość wzdłuż dolnej krawędzi. Strefy: strefy częstotliwości i skala. Analizator: pełna siatka z poziomem każdej strefy. Słupki, LED i Lustro: kolumny pod okładką. Promienie: słupki wokół okładki. Okrąg: okrąg ze słupków na okładce.",
    ),
    style_cover: SharedString::new_static("Na okładce"),
    style_silhouette: SharedString::new_static("Sylwetka"),
    style_zones: SharedString::new_static("Strefy"),
    style_analyzer: SharedString::new_static("Analizator"),
    style_bars: SharedString::new_static("Słupki"),
    style_led: SharedString::new_static("LED"),
    style_mirror: SharedString::new_static("Lustro"),
    style_rays: SharedString::new_static("Promienie"),
    style_circle: SharedString::new_static("Okrąg"),
    color_by_frequency: SharedString::new_static("Kolor według częstotliwości"),
    color_by_frequency_desc: SharedString::new_static(
        "Dla słupków i pierścieni. Włączone: kolory biegną od basów do sopranów. Wyłączone: od cichych do głośnych. Pochodzą z okładki, gdy włączono „Motyw według okładki”, inaczej z motywu.",
    ),
    shade_by_level: SharedString::new_static("Ekspozycja według poziomu"),
    shade_by_level_desc: SharedString::new_static(
        "Ciche partie są ciemne, a głośne rozświetlają się najjaśniejszym, najczystszym odcieniem swojego koloru, jako gradient wzdłuż każdego słupka.",
    ),
    edge_colors: SharedString::new_static("Kolory z krawędzi okładki"),
    edge_colors_desc: SharedString::new_static(
        "Dla stylów Promienie i Okrąg, zamiast innych kolorów. Każdy słupek ma kolor tego miejsca na krawędzi okładki, na które wskazuje. „Ekspozycja według poziomu” działa też tutaj.",
    ),
    peak_caps: SharedString::new_static("Znaczniki szczytów"),
    peak_caps_desc: SharedString::new_static(
        "Znaczniki nad słupkami, które przez chwilę trzymają najwyższy poziom, a potem opadają. Dla stylów Słupki, LED, Promienie i Okrąg.",
    ),
    beat_response: SharedString::new_static("Reakcja na uderzenia"),
    beat_response_desc: SharedString::new_static(
        "Uderzenia stopy i basu dają łagodny błysk światła. Dla wszystkich stylów oprócz stylu Analizator. Nie działa, gdy w systemie włączono ograniczenie ruchu.",
    ),
    tilt: SharedString::new_static("Nachylenie"),
    tilt_desc: SharedString::new_static(
        "Podnosi wysokie tony wokół 1 kHz o tyle dB na oktawę, by zrównoważony miks wyglądał płasko. Analizatory do miksu używają 4.5; „Wył.” pokazuje widmo bez zmian.",
    ),
    tilt_off: SharedString::new_static("Wył."),
    smoothing: SharedString::new_static("Wygładzanie"),
    smoothing_desc: SharedString::new_static(
        "Jak szeroki fragment widma uśrednia każdy punkt, w oktawach. „Auto” używa 1/3 dla stylów „Na okładce” i „Sylwetka” oraz 1/6 dla pozostałych.",
    ),
    smoothing_auto: SharedString::new_static("Auto"),
    frame_rate: SharedString::new_static("Liczba klatek"),
    frame_rate_desc: SharedString::new_static(
        "60 klatek na sekundę (zalecane) jest płynne. 120 pomaga tylko na ekranie 120 Hz i podwaja obciążenie procesora i baterii; 30 zmniejsza je o połowę.",
    ),
};

static CS: SpectrumStrings = SpectrumStrings {
    title: SharedString::new_static("Analyzátor spektra"),
    about: SharedString::new_static("Spektrum se kreslí v zobrazení obalu."),
    show: SharedString::new_static("Zobrazit spektrum"),
    hide: SharedString::new_static("Skrýt spektrum"),
    unavailable: SharedString::new_static("Spektrum není dostupné při přenosu do zařízení"),
    style: SharedString::new_static("Styl"),
    style_desc: SharedString::new_static(
        "Na obalu: křivka podél spodního okraje obalu. Silueta: křivka přes celou šířku podél spodního okraje. Zóny: frekvenční zóny a stupnice. Analyzátor: celá mřížka s úrovní každé zóny. Sloupce, LED a Zrcadlo: sloupce pod obalem. Paprsky: sloupce kolem obalu. Kruh: kruh ze sloupců na obalu.",
    ),
    style_cover: SharedString::new_static("Na obalu"),
    style_silhouette: SharedString::new_static("Silueta"),
    style_zones: SharedString::new_static("Zóny"),
    style_analyzer: SharedString::new_static("Analyzátor"),
    style_bars: SharedString::new_static("Sloupce"),
    style_led: SharedString::new_static("LED"),
    style_mirror: SharedString::new_static("Zrcadlo"),
    style_rays: SharedString::new_static("Paprsky"),
    style_circle: SharedString::new_static("Kruh"),
    color_by_frequency: SharedString::new_static("Barva podle frekvence"),
    color_by_frequency_desc: SharedString::new_static(
        "Pro sloupce a prstence. Zapnuto: barvy jdou od basů k výškám. Vypnuto: od tichých k hlasitým. Pocházejí z obalu, je-li zapnuto „Motiv podle obalu“, jinak z motivu.",
    ),
    shade_by_level: SharedString::new_static("Expozice podle úrovně"),
    shade_by_level_desc: SharedString::new_static(
        "Tiché části jsou tmavé a hlasité se rozzáří ve své nejjasnější a nejčistší barvě, jako přechod podél každého sloupce.",
    ),
    edge_colors: SharedString::new_static("Barvy z okraje obalu"),
    edge_colors_desc: SharedString::new_static(
        "Pro Paprsky a Kruh, místo ostatních barev. Každý sloupec má barvu toho místa na okraji obalu, kam míří. „Expozice podle úrovně“ funguje i zde.",
    ),
    peak_caps: SharedString::new_static("Značky špiček"),
    peak_caps_desc: SharedString::new_static(
        "Značky nad sloupci, které chvíli drží nejvyšší úroveň a pak klesnou. Pro Sloupce, LED, Paprsky a Kruh.",
    ),
    beat_response: SharedString::new_static("Reakce na údery"),
    beat_response_desc: SharedString::new_static(
        "Údery kopáku a basy vyvolají jemné rozsvícení. Pro všechny styly kromě stylu Analyzátor. Zůstává vypnutá, když systém omezuje pohyb.",
    ),
    tilt: SharedString::new_static("Sklon"),
    tilt_desc: SharedString::new_static(
        "Zvedne výšky kolem 1 kHz o tolik dB na oktávu, aby vyvážený mix vypadal rovně. Analyzátory pro mix používají 4.5; „Vyp.“ ukáže spektrum tak, jak je.",
    ),
    tilt_off: SharedString::new_static("Vyp."),
    smoothing: SharedString::new_static("Vyhlazení"),
    smoothing_desc: SharedString::new_static(
        "Jak širokou část spektra každý bod průměruje, v oktávách. „Auto“ použije 1/3 pro „Na obalu“ a „Silueta“ a 1/6 pro ostatní styly.",
    ),
    smoothing_auto: SharedString::new_static("Auto"),
    frame_rate: SharedString::new_static("Snímková frekvence"),
    frame_rate_desc: SharedString::new_static(
        "60 snímků za sekundu (doporučeno) je plynulých. 120 pomůže jen na displeji 120 Hz a zdvojnásobí zátěž procesoru a baterie; 30 ji sníží na polovinu.",
    ),
};

static TR: SpectrumStrings = SpectrumStrings {
    title: SharedString::new_static("Spektrum analizörü"),
    about: SharedString::new_static("Spektrum kapak görünümünde çizilir."),
    show: SharedString::new_static("Spektrumu göster"),
    hide: SharedString::new_static("Spektrumu gizle"),
    unavailable: SharedString::new_static("Bir cihaza yayın yapılırken spektrum kullanılamaz"),
    style: SharedString::new_static("Stil"),
    style_desc: SharedString::new_static(
        "Kapakta: kapağın alt kenarı boyunca bir eğri. Siluet: alt kenar boyunca tüm genişliği kaplayan bir eğri. Bölgeler: frekans bölgeleri ve bir ölçek. Analizör: bölge seviyeleriyle birlikte tam ızgara. Çubuklar, LED ve Ayna: kapağın altında sütunlar. Işınlar: kapağın çevresinde çubuklar. Daire: kapağın üzerinde çubuklardan bir daire.",
    ),
    style_cover: SharedString::new_static("Kapakta"),
    style_silhouette: SharedString::new_static("Siluet"),
    style_zones: SharedString::new_static("Bölgeler"),
    style_analyzer: SharedString::new_static("Analizör"),
    style_bars: SharedString::new_static("Çubuklar"),
    style_led: SharedString::new_static("LED"),
    style_mirror: SharedString::new_static("Ayna"),
    style_rays: SharedString::new_static("Işınlar"),
    style_circle: SharedString::new_static("Daire"),
    color_by_frequency: SharedString::new_static("Frekansa göre renk"),
    color_by_frequency_desc: SharedString::new_static(
        "Çubuklar ve halkalar için. Açık: renkler baslardan tizlere uzanır. Kapalı: sessizden yükseğe. “Temayı kapağa uyarla” açıkken kapaktan, aksi halde temadan alınır.",
    ),
    shade_by_level: SharedString::new_static("Seviyeye göre pozlama"),
    shade_by_level_desc: SharedString::new_static(
        "Sessiz kısımlar koyudur, yüksek kısımlar kendi renginin en parlak ve en saf tonunda ışıldar; her çubuk boyunca geçişlidir.",
    ),
    edge_colors: SharedString::new_static("Kapağın kenarındaki renkler"),
    edge_colors_desc: SharedString::new_static(
        "Işınlar ve Daire için, diğer renklerin yerine. Her çubuk, kapağın kenarında yöneldiği yerin rengini alır. “Seviyeye göre pozlama” burada da çalışır.",
    ),
    peak_caps: SharedString::new_static("Tepe işaretleri"),
    peak_caps_desc: SharedString::new_static(
        "Çubukların üstünde en yüksek seviyeyi kısa süre tutup sonra düşen işaretler. Çubuklar, LED, Işınlar ve Daire için.",
    ),
    beat_response: SharedString::new_static("Vuruş tepkisi"),
    beat_response_desc: SharedString::new_static(
        "Kick ve bas vuruşları yumuşak bir ışık darbesi verir. Analizör dışındaki tüm stiller için. Sistemde hareketi azaltma açıkken çalışmaz.",
    ),
    tilt: SharedString::new_static("Eğim"),
    tilt_desc: SharedString::new_static(
        "Dengeli bir miks düz görünsün diye 1 kHz çevresinde tizleri oktav başına bu kadar dB yükseltir. Miks analizörleri 4.5 kullanır; \"Kapalı\" spektrumu olduğu gibi gösterir.",
    ),
    tilt_off: SharedString::new_static("Kapalı"),
    smoothing: SharedString::new_static("Yumuşatma"),
    smoothing_desc: SharedString::new_static(
        "Her noktanın spektrumun ne kadar geniş bir bölümünün ortalamasını aldığı, oktav cinsinden. \"Otomatik\", \"Kapakta\" ve \"Siluet\" için 1/3, diğer stiller için 1/6 kullanır.",
    ),
    smoothing_auto: SharedString::new_static("Otomatik"),
    frame_rate: SharedString::new_static("Kare hızı"),
    frame_rate_desc: SharedString::new_static(
        "Saniyede 60 kare (önerilen) akıcıdır. 120 kare yalnızca 120 Hz ekranda fark yaratır ve işlemci ile pil yükünü ikiye katlar; 30 kare bu yükü yarıya indirir.",
    ),
};

static ZH: SpectrumStrings = SpectrumStrings {
    title: SharedString::new_static("频谱分析"),
    about: SharedString::new_static("频谱显示在封面视图中。"),
    show: SharedString::new_static("显示频谱"),
    hide: SharedString::new_static("隐藏频谱"),
    unavailable: SharedString::new_static("投放到设备时无法显示频谱"),
    style: SharedString::new_static("样式"),
    style_desc: SharedString::new_static(
        "封面上：沿封面底边的一条曲线。剪影：沿底边横跨整个宽度的一条曲线。分区：频段分区和刻度。分析仪：带各分区电平的完整网格。柱状、LED 和镜像：封面下方的柱形。射线：环绕封面的柱条。圆环：封面上由柱条组成的圆环。",
    ),
    style_cover: SharedString::new_static("封面上"),
    style_silhouette: SharedString::new_static("剪影"),
    style_zones: SharedString::new_static("分区"),
    style_analyzer: SharedString::new_static("分析仪"),
    style_bars: SharedString::new_static("柱状"),
    style_led: SharedString::new_static("LED"),
    style_mirror: SharedString::new_static("镜像"),
    style_rays: SharedString::new_static("射线"),
    style_circle: SharedString::new_static("圆环"),
    color_by_frequency: SharedString::new_static("按频率着色"),
    color_by_frequency_desc: SharedString::new_static(
        "用于柱形和环形。开启：颜色从低音过渡到高音。关闭：从轻到响。开启“主题跟随封面”时颜色取自封面，否则取自主题。",
    ),
    shade_by_level: SharedString::new_static("按电平调节曝光"),
    shade_by_level_desc: SharedString::new_static(
        "安静处较暗，响亮处以其最明亮、最纯净的颜色亮起，沿每根柱条渐变。",
    ),
    edge_colors: SharedString::new_static("取自封面边缘的颜色"),
    edge_colors_desc: SharedString::new_static(
        "用于射线和圆环，代替其他颜色。每根柱条采用它所指向的封面边缘处的颜色。“按电平调节曝光”在此同样有效。",
    ),
    peak_caps: SharedString::new_static("峰值标记"),
    peak_caps_desc: SharedString::new_static(
        "柱条上方的标记，短暂保持最高电平后落下。用于柱状、LED、射线和圆环。",
    ),
    beat_response: SharedString::new_static("节拍响应"),
    beat_response_desc: SharedString::new_static(
        "底鼓和贝斯的重击会带来柔和的光线脉动。适用于除“分析仪”以外的所有样式。系统开启“减弱动态效果”时不生效。",
    ),
    tilt: SharedString::new_static("倾斜"),
    tilt_desc: SharedString::new_static(
        "以 1 kHz 为中心，每倍频程把高频抬高这么多 dB，让均衡的混音看起来是平的。混音用的分析仪采用 4.5；“关”按原样显示频谱。",
    ),
    tilt_off: SharedString::new_static("关"),
    smoothing: SharedString::new_static("平滑"),
    smoothing_desc: SharedString::new_static(
        "每个点对多宽的一段频谱取平均，以倍频程计。“自动”对“封面上”和“剪影”用 1/3，对其他样式用 1/6。",
    ),
    smoothing_auto: SharedString::new_static("自动"),
    frame_rate: SharedString::new_static("帧率"),
    frame_rate_desc: SharedString::new_static(
        "每秒 60 帧（推荐）已足够流畅。120 帧只在 120 Hz 屏幕上有效，并会让处理器和电池的负担翻倍；30 帧可将负担减半。",
    ),
};

static JA: SpectrumStrings = SpectrumStrings {
    title: SharedString::new_static("スペクトラムアナライザー"),
    about: SharedString::new_static("スペクトラムはカバー表示に描かれます。"),
    show: SharedString::new_static("スペクトラムを表示"),
    hide: SharedString::new_static("スペクトラムを隠す"),
    unavailable: SharedString::new_static("デバイスへのキャスト中はスペクトラムを表示できません"),
    style: SharedString::new_static("スタイル"),
    style_desc: SharedString::new_static(
        "カバー上：カバーの下端に沿った曲線。シルエット：下端に沿って横幅いっぱいに広がる曲線。ゾーン：周波数ゾーンと目盛り。アナライザー：ゾーンごとのレベル付きの完全なグリッド。バー、LED、ミラー：カバーの下に並ぶ棒。光線：カバーを囲むバー。サークル：カバー上に並ぶバーの円。",
    ),
    style_cover: SharedString::new_static("カバー上"),
    style_silhouette: SharedString::new_static("シルエット"),
    style_zones: SharedString::new_static("ゾーン"),
    style_analyzer: SharedString::new_static("アナライザー"),
    style_bars: SharedString::new_static("バー"),
    style_led: SharedString::new_static("LED"),
    style_mirror: SharedString::new_static("ミラー"),
    style_rays: SharedString::new_static("光線"),
    style_circle: SharedString::new_static("サークル"),
    color_by_frequency: SharedString::new_static("周波数で色分け"),
    color_by_frequency_desc: SharedString::new_static(
        "バーとリング用。オン：低音から高音へ色が変わります。オフ：小さい音から大きい音へ変わります。「カバーに合わせたテーマ」がオンのときはカバーの色、それ以外ではテーマの色を使います。",
    ),
    shade_by_level: SharedString::new_static("レベルで露出を変える"),
    shade_by_level_desc: SharedString::new_static(
        "小さい音は暗く、大きい音はその色の最も明るく鮮やかな色で光り、各バーに沿ってグラデーションになります。",
    ),
    edge_colors: SharedString::new_static("カバーの端の色を使う"),
    edge_colors_desc: SharedString::new_static(
        "光線とサークル用。ほかの色の代わりに、各バーが指すカバーの端の色になります。「レベルで露出を変える」も併用できます。",
    ),
    peak_caps: SharedString::new_static("ピークマーク"),
    peak_caps_desc: SharedString::new_static(
        "バーの上で最大レベルを少しの間保持し、その後落ちる目印です。バー、LED、光線、サークル用。",
    ),
    beat_response: SharedString::new_static("ビートへの反応"),
    beat_response_desc: SharedString::new_static(
        "キックやベースの打音に合わせて、光がやわらかく脈打ちます。アナライザー以外のすべてのスタイル用。システムで視差効果や動きを減らす設定がオンの間は動作しません。",
    ),
    tilt: SharedString::new_static("傾き"),
    tilt_desc: SharedString::new_static(
        "1 kHz を中心に、高域を 1 オクターブあたりこの dB だけ持ち上げ、バランスの取れたミックスが平らに見えるようにします。ミックス用のアナライザーは 4.5 を使います。「オフ」はスペクトラムをそのまま表示します。",
    ),
    tilt_off: SharedString::new_static("オフ"),
    smoothing: SharedString::new_static("スムージング"),
    smoothing_desc: SharedString::new_static(
        "各点がスペクトラムのどれだけの幅を平均するか（オクターブ単位）。「自動」は「カバー上」「シルエット」で 1/3、その他のスタイルで 1/6 を使います。",
    ),
    smoothing_auto: SharedString::new_static("自動"),
    frame_rate: SharedString::new_static("フレームレート"),
    frame_rate_desc: SharedString::new_static(
        "毎秒 60 フレーム（推奨）で十分滑らかです。120 フレームは 120 Hz の画面でのみ効果があり、プロセッサとバッテリーへの負荷が倍になります。30 フレームでは負荷が半分になります。",
    ),
};

static KO: SpectrumStrings = SpectrumStrings {
    title: SharedString::new_static("스펙트럼 분석기"),
    about: SharedString::new_static("스펙트럼은 커버 보기에 그려집니다."),
    show: SharedString::new_static("스펙트럼 보기"),
    hide: SharedString::new_static("스펙트럼 숨기기"),
    unavailable: SharedString::new_static("기기로 캐스팅하는 동안에는 스펙트럼을 볼 수 없습니다"),
    style: SharedString::new_static("스타일"),
    style_desc: SharedString::new_static(
        "커버 위: 커버 아래쪽 가장자리를 따라가는 곡선. 실루엣: 아래쪽 가장자리를 따라 전체 너비에 걸친 곡선. 구역: 주파수 구역과 눈금. 분석기: 구역별 레벨이 표시되는 전체 격자. 막대, LED, 대칭: 커버 아래의 막대. 광선: 커버를 둘러싼 막대. 원형: 커버 위에 원을 이루는 막대.",
    ),
    style_cover: SharedString::new_static("커버 위"),
    style_silhouette: SharedString::new_static("실루엣"),
    style_zones: SharedString::new_static("구역"),
    style_analyzer: SharedString::new_static("분석기"),
    style_bars: SharedString::new_static("막대"),
    style_led: SharedString::new_static("LED"),
    style_mirror: SharedString::new_static("대칭"),
    style_rays: SharedString::new_static("광선"),
    style_circle: SharedString::new_static("원형"),
    color_by_frequency: SharedString::new_static("주파수별 색상"),
    color_by_frequency_desc: SharedString::new_static(
        "막대와 고리에 적용됩니다. 켜면 저음에서 고음으로, 끄면 작은 소리에서 큰 소리로 색이 바뀝니다. '커버에 맞춘 테마'이(가) 켜져 있으면 커버의 색을, 아니면 테마의 색을 씁니다.",
    ),
    shade_by_level: SharedString::new_static("레벨에 따른 노출"),
    shade_by_level_desc: SharedString::new_static(
        "작은 소리는 어둡게, 큰 소리는 해당 색의 가장 밝고 선명한 색으로 빛나며 각 막대를 따라 그라데이션으로 표시합니다.",
    ),
    edge_colors: SharedString::new_static("커버 가장자리 색상"),
    edge_colors_desc: SharedString::new_static(
        "광선과 원형에서 다른 색상 대신 사용합니다. 각 막대가 가리키는 커버 가장자리의 색을 띱니다. ‘레벨에 따른 노출’도 함께 쓸 수 있습니다.",
    ),
    peak_caps: SharedString::new_static("피크 표시"),
    peak_caps_desc: SharedString::new_static(
        "막대 위에서 최고 레벨을 잠시 유지했다가 떨어지는 표시입니다. 막대, LED, 광선, 원형에 적용됩니다.",
    ),
    beat_response: SharedString::new_static("비트 반응"),
    beat_response_desc: SharedString::new_static(
        "킥과 베이스 타격에 맞춰 빛이 부드럽게 일렁입니다. 분석기를 제외한 모든 스타일에 적용됩니다. 시스템에서 동작 줄이기가 켜져 있으면 작동하지 않습니다.",
    ),
    tilt: SharedString::new_static("기울기"),
    tilt_desc: SharedString::new_static(
        "1 kHz를 중심으로 옥타브당 이만큼 dB씩 고음을 올려, 균형 잡힌 믹스가 평평하게 보이도록 합니다. 믹싱용 분석기는 4.5를 씁니다. '끔'은 스펙트럼을 그대로 보여 줍니다.",
    ),
    tilt_off: SharedString::new_static("끔"),
    smoothing: SharedString::new_static("스무딩"),
    smoothing_desc: SharedString::new_static(
        "각 점이 스펙트럼을 얼마나 넓게 평균하는지(옥타브 단위). '자동'은 '커버 위', '실루엣'에 1/3, 나머지 스타일에 1/6을 씁니다.",
    ),
    smoothing_auto: SharedString::new_static("자동"),
    frame_rate: SharedString::new_static("프레임 속도"),
    frame_rate_desc: SharedString::new_static(
        "초당 60프레임(권장)이면 충분히 부드럽습니다. 120프레임은 120Hz 화면에서만 효과가 있고 프로세서와 배터리 부담이 두 배가 되며, 30프레임은 부담을 절반으로 줄입니다.",
    ),
};

static VI: SpectrumStrings = SpectrumStrings {
    title: SharedString::new_static("Phân tích phổ"),
    about: SharedString::new_static("Phổ được vẽ trong chế độ xem bìa."),
    show: SharedString::new_static("Hiện phổ"),
    hide: SharedString::new_static("Ẩn phổ"),
    unavailable: SharedString::new_static("Không thể xem phổ khi đang truyền tới thiết bị"),
    style: SharedString::new_static("Kiểu"),
    style_desc: SharedString::new_static(
        "Trên bìa: một đường cong dọc mép dưới của bìa. Bóng: một đường cong trải hết chiều rộng dọc mép dưới. Vùng: các vùng tần số và một thang đo. Bộ phân tích: lưới đầy đủ kèm mức của từng vùng. Cột, LED và Đối xứng: các cột bên dưới bìa. Tia: các cột bao quanh bìa. Vòng tròn: một vòng tròn các cột trên bìa.",
    ),
    style_cover: SharedString::new_static("Trên bìa"),
    style_silhouette: SharedString::new_static("Bóng"),
    style_zones: SharedString::new_static("Vùng"),
    style_analyzer: SharedString::new_static("Bộ phân tích"),
    style_bars: SharedString::new_static("Cột"),
    style_led: SharedString::new_static("LED"),
    style_mirror: SharedString::new_static("Đối xứng"),
    style_rays: SharedString::new_static("Tia"),
    style_circle: SharedString::new_static("Vòng tròn"),
    color_by_frequency: SharedString::new_static("Màu theo tần số"),
    color_by_frequency_desc: SharedString::new_static(
        "Cho các cột và vòng. Bật: màu chuyển từ âm trầm đến âm bổng. Tắt: từ nhỏ đến to. Màu lấy từ bìa khi bật “Giao diện theo ảnh bìa”, nếu không thì từ giao diện.",
    ),
    shade_by_level: SharedString::new_static("Phơi sáng theo mức"),
    shade_by_level_desc: SharedString::new_static(
        "Phần nhỏ tiếng thì tối, phần to bừng sáng bằng màu rực rỡ và tinh khiết nhất của nó, chuyển dần dọc theo mỗi cột.",
    ),
    edge_colors: SharedString::new_static("Màu từ mép bìa"),
    edge_colors_desc: SharedString::new_static(
        "Dành cho Tia và Vòng tròn, thay cho các màu khác. Mỗi cột lấy màu của mép bìa mà nó hướng tới. “Phơi sáng theo mức” cũng dùng được ở đây.",
    ),
    peak_caps: SharedString::new_static("Vạch đỉnh"),
    peak_caps_desc: SharedString::new_static(
        "Vạch phía trên các cột giữ mức cao nhất trong chốc lát rồi rơi xuống. Dành cho Cột, LED, Tia và Vòng tròn.",
    ),
    beat_response: SharedString::new_static("Phản ứng theo nhịp"),
    beat_response_desc: SharedString::new_static(
        "Tiếng trống kick và tiếng bass tạo ra nhịp sáng nhẹ. Dành cho mọi kiểu trừ Bộ phân tích. Không hoạt động khi hệ thống bật giảm chuyển động.",
    ),
    tilt: SharedString::new_static("Độ nghiêng"),
    tilt_desc: SharedString::new_static(
        "Nâng dải cao quanh 1 kHz thêm chừng ấy dB mỗi quãng tám để một bản mix cân bằng trông phẳng. Các bộ phân tích dùng khi mix chọn 4.5; \"Tắt\" hiện phổ đúng như nó là.",
    ),
    tilt_off: SharedString::new_static("Tắt"),
    smoothing: SharedString::new_static("Làm mượt"),
    smoothing_desc: SharedString::new_static(
        "Mỗi điểm lấy trung bình trên một đoạn phổ rộng bao nhiêu, tính bằng quãng tám. \"Tự động\" dùng 1/3 cho \"Trên bìa\" và \"Bóng\", 1/6 cho các kiểu còn lại.",
    ),
    smoothing_auto: SharedString::new_static("Tự động"),
    frame_rate: SharedString::new_static("Tốc độ khung hình"),
    frame_rate_desc: SharedString::new_static(
        "60 khung hình mỗi giây (khuyến nghị) đã mượt. 120 chỉ có ích trên màn hình 120 Hz và tăng gấp đôi tải cho bộ xử lý và pin; 30 giảm tải đi một nửa.",
    ),
};

static ID: SpectrumStrings = SpectrumStrings {
    title: SharedString::new_static("Penganalisis spektrum"),
    about: SharedString::new_static("Spektrum digambar di tampilan sampul."),
    show: SharedString::new_static("Tampilkan spektrum"),
    hide: SharedString::new_static("Sembunyikan spektrum"),
    unavailable: SharedString::new_static("Spektrum tidak tersedia selama transmisi ke perangkat"),
    style: SharedString::new_static("Gaya"),
    style_desc: SharedString::new_static(
        "Di sampul: kurva di sepanjang tepi bawah sampul. Siluet: kurva selebar tampilan di sepanjang tepi bawah. Zona: zona frekuensi dan skala. Penganalisis: kisi lengkap dengan level setiap zona. Batang, LED, dan Cermin: kolom di bawah sampul. Sinar: batang di sekeliling sampul. Lingkaran: lingkaran batang di atas sampul.",
    ),
    style_cover: SharedString::new_static("Di sampul"),
    style_silhouette: SharedString::new_static("Siluet"),
    style_zones: SharedString::new_static("Zona"),
    style_analyzer: SharedString::new_static("Penganalisis"),
    style_bars: SharedString::new_static("Batang"),
    style_led: SharedString::new_static("LED"),
    style_mirror: SharedString::new_static("Cermin"),
    style_rays: SharedString::new_static("Sinar"),
    style_circle: SharedString::new_static("Lingkaran"),
    color_by_frequency: SharedString::new_static("Warna menurut frekuensi"),
    color_by_frequency_desc: SharedString::new_static(
        "Untuk batang dan cincin. Aktif: warna bergerak dari bass ke treble. Nonaktif: dari pelan ke keras. Warna diambil dari sampul saat “Tema mengikuti sampul” aktif, selain itu dari tema.",
    ),
    shade_by_level: SharedString::new_static("Eksposur menurut level"),
    shade_by_level_desc: SharedString::new_static(
        "Bagian pelan gelap dan bagian keras menyala dalam warnanya yang paling cerah dan murni, sebagai gradasi sepanjang tiap batang.",
    ),
    edge_colors: SharedString::new_static("Warna dari tepi sampul"),
    edge_colors_desc: SharedString::new_static(
        "Untuk Sinar dan Lingkaran, menggantikan warna lainnya. Tiap batang memakai warna tepi sampul yang ditujunya. “Eksposur menurut level” juga berlaku di sini.",
    ),
    peak_caps: SharedString::new_static("Penanda puncak"),
    peak_caps_desc: SharedString::new_static(
        "Penanda di atas batang yang menahan level tertinggi sesaat lalu turun. Untuk Batang, LED, Sinar, dan Lingkaran.",
    ),
    beat_response: SharedString::new_static("Respons ketukan"),
    beat_response_desc: SharedString::new_static(
        "Hentakan kick dan bas memberi denyut cahaya yang lembut. Untuk semua gaya kecuali Penganalisis. Tetap mati selama sistem mengurangi gerakan.",
    ),
    tilt: SharedString::new_static("Kemiringan"),
    tilt_desc: SharedString::new_static(
        "Menaikkan frekuensi tinggi di sekitar 1 kHz sebanyak ini dB per oktaf agar mix yang seimbang tampak datar. Penganalisis untuk mixing memakai 4.5; \"Mati\" menampilkan spektrum apa adanya.",
    ),
    tilt_off: SharedString::new_static("Mati"),
    smoothing: SharedString::new_static("Penghalusan"),
    smoothing_desc: SharedString::new_static(
        "Seberapa lebar bagian spektrum yang dirata-rata oleh setiap titik, dalam oktaf. \"Otomatis\" memakai 1/3 untuk \"Di sampul\" dan \"Siluet\" serta 1/6 untuk gaya lainnya.",
    ),
    smoothing_auto: SharedString::new_static("Otomatis"),
    frame_rate: SharedString::new_static("Laju bingkai"),
    frame_rate_desc: SharedString::new_static(
        "60 bingkai per detik (disarankan) sudah mulus. 120 hanya berguna di layar 120 Hz dan menggandakan beban prosesor dan baterai; 30 memangkasnya hingga separuh.",
    ),
};

static TH: SpectrumStrings = SpectrumStrings {
    title: SharedString::new_static("ตัววิเคราะห์สเปกตรัม"),
    about: SharedString::new_static("สเปกตรัมแสดงในมุมมองปก"),
    show: SharedString::new_static("แสดงสเปกตรัม"),
    hide: SharedString::new_static("ซ่อนสเปกตรัม"),
    unavailable: SharedString::new_static("ไม่สามารถแสดงสเปกตรัมขณะส่งไปยังอุปกรณ์"),
    style: SharedString::new_static("รูปแบบ"),
    style_desc: SharedString::new_static(
        "บนปก: เส้นโค้งตามขอบล่างของปก เงา: เส้นโค้งเต็มความกว้างตามขอบล่าง โซน: โซนความถี่และสเกล ตัววิเคราะห์: ตารางเต็มพร้อมระดับของแต่ละโซน แท่ง, LED และสะท้อน: แท่งใต้ปก รังสี: แท่งรอบปก วงกลม: วงกลมของแท่งบนปก",
    ),
    style_cover: SharedString::new_static("บนปก"),
    style_silhouette: SharedString::new_static("เงา"),
    style_zones: SharedString::new_static("โซน"),
    style_analyzer: SharedString::new_static("ตัววิเคราะห์"),
    style_bars: SharedString::new_static("แท่ง"),
    style_led: SharedString::new_static("LED"),
    style_mirror: SharedString::new_static("สะท้อน"),
    style_rays: SharedString::new_static("รังสี"),
    style_circle: SharedString::new_static("วงกลม"),
    color_by_frequency: SharedString::new_static("สีตามความถี่"),
    color_by_frequency_desc: SharedString::new_static(
        "สำหรับแท่งและวงแหวน เปิด: สีไล่จากเสียงทุ้มไปเสียงแหลม ปิด: จากเบาไปดัง สีมาจากปกเมื่อเปิด “ธีมตามปกอัลบั้ม” มิฉะนั้นมาจากธีม",
    ),
    shade_by_level: SharedString::new_static("การรับแสงตามระดับเสียง"),
    shade_by_level_desc: SharedString::new_static(
        "เสียงเบาจะมืด เสียงดังจะสว่างขึ้นเป็นสีเดิมที่สดและสว่างที่สุด ไล่ระดับไปตามแต่ละแท่ง",
    ),
    edge_colors: SharedString::new_static("สีจากขอบปก"),
    edge_colors_desc: SharedString::new_static(
        "สำหรับรังสีและวงกลม ใช้แทนสีอื่น แต่ละแท่งใช้สีของขอบปกตรงจุดที่ชี้ไป ใช้ร่วมกับ “การรับแสงตามระดับเสียง” ได้",
    ),
    peak_caps: SharedString::new_static("ขีดบอกค่าสูงสุด"),
    peak_caps_desc: SharedString::new_static(
        "ขีดเหนือแท่งที่ค้างระดับสูงสุดไว้ชั่วครู่แล้วตกลงมา สำหรับแท่ง, LED, รังสี และวงกลม",
    ),
    beat_response: SharedString::new_static("ตอบสนองต่อจังหวะ"),
    beat_response_desc: SharedString::new_static(
        "เสียงกระเดื่องและเสียงเบสทำให้แสงสว่างขึ้นอย่างนุ่มนวล สำหรับทุกสไตล์ยกเว้นตัววิเคราะห์ จะไม่ทำงานเมื่อระบบตั้งค่าให้ลดการเคลื่อนไหว",
    ),
    tilt: SharedString::new_static("ความเอียง"),
    tilt_desc: SharedString::new_static(
        "ยกเสียงแหลมรอบ 1 kHz ขึ้นตามจำนวน dB ต่ออ็อกเทฟนี้ เพื่อให้มิกซ์ที่สมดุลดูเรียบ ตัววิเคราะห์สำหรับมิกซ์ใช้ 4.5 ส่วน \"ปิด\" แสดงสเปกตรัมตามจริง",
    ),
    tilt_off: SharedString::new_static("ปิด"),
    smoothing: SharedString::new_static("การปรับเรียบ"),
    smoothing_desc: SharedString::new_static(
        "แต่ละจุดเฉลี่ยสเปกตรัมกว้างเท่าใด หน่วยเป็นอ็อกเทฟ \"อัตโนมัติ\" ใช้ 1/3 สำหรับ \"บนปก\" และ \"เงา\" และ 1/6 สำหรับรูปแบบอื่น",
    ),
    smoothing_auto: SharedString::new_static("อัตโนมัติ"),
    frame_rate: SharedString::new_static("อัตราเฟรม"),
    frame_rate_desc: SharedString::new_static(
        "60 เฟรมต่อวินาที (แนะนำ) ลื่นไหลอยู่แล้ว 120 เฟรมช่วยได้เฉพาะบนจอ 120 Hz และเพิ่มภาระของโปรเซสเซอร์และแบตเตอรี่เป็นสองเท่า ส่วน 30 เฟรมลดภาระลงครึ่งหนึ่ง",
    ),
};

static HI: SpectrumStrings = SpectrumStrings {
    title: SharedString::new_static("स्पेक्ट्रम विश्लेषक"),
    about: SharedString::new_static("स्पेक्ट्रम कवर दृश्य में बनता है।"),
    show: SharedString::new_static("स्पेक्ट्रम दिखाएँ"),
    hide: SharedString::new_static("स्पेक्ट्रम छिपाएँ"),
    unavailable: SharedString::new_static("किसी डिवाइस पर कास्ट करते समय स्पेक्ट्रम उपलब्ध नहीं है"),
    style: SharedString::new_static("शैली"),
    style_desc: SharedString::new_static(
        "कवर पर: कवर के निचले किनारे के साथ एक वक्र। छाया: निचले किनारे के साथ पूरी चौड़ाई में एक वक्र। ज़ोन: आवृत्ति ज़ोन और एक पैमाना। विश्लेषक: हर ज़ोन के स्तर के साथ पूरा ग्रिड। बार, LED और प्रतिबिंब: कवर के नीचे स्तंभ। किरणें: कवर के चारों ओर बार। वृत्त: कवर पर बार का एक वृत्त।",
    ),
    style_cover: SharedString::new_static("कवर पर"),
    style_silhouette: SharedString::new_static("छाया"),
    style_zones: SharedString::new_static("ज़ोन"),
    style_analyzer: SharedString::new_static("विश्लेषक"),
    style_bars: SharedString::new_static("बार"),
    style_led: SharedString::new_static("LED"),
    style_mirror: SharedString::new_static("प्रतिबिंब"),
    style_rays: SharedString::new_static("किरणें"),
    style_circle: SharedString::new_static("वृत्त"),
    color_by_frequency: SharedString::new_static("आवृत्ति के अनुसार रंग"),
    color_by_frequency_desc: SharedString::new_static(
        "बार और घेरों के लिए। चालू: रंग बेस से ट्रेबल तक बदलते हैं। बंद: धीमे से तेज़ तक। “कवर के अनुसार थीम” चालू होने पर रंग कवर से आते हैं, वरना थीम से।",
    ),
    shade_by_level: SharedString::new_static("स्तर के अनुसार एक्सपोज़र"),
    shade_by_level_desc: SharedString::new_static(
        "धीमे हिस्से गहरे और तेज़ हिस्से अपने सबसे चमकीले और शुद्ध रंग में दिखते हैं, हर पट्टी पर ग्रेडिएंट के रूप में।",
    ),
    edge_colors: SharedString::new_static("कवर के किनारे के रंग"),
    edge_colors_desc: SharedString::new_static(
        "किरणों और वृत्त के लिए, बाकी रंगों की जगह। हर पट्टी कवर के उस किनारे का रंग लेती है जिसकी ओर वह इशारा करती है। “स्तर के अनुसार एक्सपोज़र” इसके साथ भी काम करता है।",
    ),
    peak_caps: SharedString::new_static("शिखर चिह्न"),
    peak_caps_desc: SharedString::new_static(
        "बार के ऊपर के चिह्न जो सबसे ऊँचे स्तर को थोड़ी देर रोककर फिर गिरते हैं। बार, LED, किरणें और वृत्त के लिए।",
    ),
    beat_response: SharedString::new_static("बीट पर प्रतिक्रिया"),
    beat_response_desc: SharedString::new_static(
        "किक और बेस की चोट पर रोशनी हल्के से धड़कती है। विश्लेषक को छोड़कर हर शैली के लिए। सिस्टम में गति कम करने की सेटिंग चालू होने पर यह बंद रहता है।",
    ),
    tilt: SharedString::new_static("झुकाव"),
    tilt_desc: SharedString::new_static(
        "1 kHz के आसपास ऊँची आवृत्तियों को प्रति ऑक्टेव इतने dB उठाता है कि संतुलित मिक्स सपाट दिखे। मिक्सिंग वाले विश्लेषक 4.5 इस्तेमाल करते हैं; \"बंद\" स्पेक्ट्रम को जैसा है वैसा दिखाता है।",
    ),
    tilt_off: SharedString::new_static("बंद"),
    smoothing: SharedString::new_static("स्मूदिंग"),
    smoothing_desc: SharedString::new_static(
        "हर बिंदु स्पेक्ट्रम के कितने चौड़े हिस्से का औसत लेता है, ऑक्टेव में। \"स्वतः\" \"कवर पर\" और \"छाया\" के लिए 1/3 तथा बाकी शैलियों के लिए 1/6 इस्तेमाल करता है।",
    ),
    smoothing_auto: SharedString::new_static("स्वतः"),
    frame_rate: SharedString::new_static("फ़्रेम दर"),
    frame_rate_desc: SharedString::new_static(
        "60 फ़्रेम प्रति सेकंड (अनुशंसित) सहज हैं। 120 सिर्फ़ 120 Hz स्क्रीन पर फ़र्क लाते हैं और प्रोसेसर व बैटरी पर भार दोगुना कर देते हैं; 30 भार आधा कर देते हैं।",
    ),
};
