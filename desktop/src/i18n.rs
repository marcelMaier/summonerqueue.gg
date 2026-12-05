use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Lang {
    En,
    De,
    Fr,
    Es,
}

impl Lang {
    pub const ALL: [Lang; 4] = [Lang::En, Lang::De, Lang::Fr, Lang::Es];

    pub fn label(self) -> &'static str {
        match self {
            Lang::En => "English",
            Lang::De => "Deutsch",
            Lang::Fr => "Français",
            Lang::Es => "Español",
        }
    }

    pub fn detect_system() -> Self {
        #[cfg(windows)]
        {
            use windows::Win32::Globalization::GetUserDefaultUILanguage;
            let lang_id = unsafe { GetUserDefaultUILanguage() };
            let primary = lang_id & 0x03FF;
            return match primary {
                0x07 => Lang::De, // German
                0x0C => Lang::Fr, // French
                0x0A => Lang::Es, // Spanish
                _ => Lang::En,
            };
        }
        #[cfg(not(windows))]
        {
            if let Ok(env_lang) = std::env::var("LANG") {
                let l = env_lang.to_lowercase();
                if l.starts_with("de") {
                    return Lang::De;
                } else if l.starts_with("fr") {
                    return Lang::Fr;
                } else if l.starts_with("es") {
                    return Lang::Es;
                }
            }
            Lang::En
        }
    }
}

pub struct Strings {
    pub waiting_for_lol: &'static str,
    pub waiting_sub: &'static str,
    pub league_connected: &'static str,
    pub phones_connected: &'static str,
    pub pair_title: &'static str,
    pub copy_url: &'static str,
    pub copied: &'static str,
    pub new_pin: &'static str,
    pub pin_label: &'static str,
    pub settings_title: &'static str,
    pub back: &'static str,
    pub language: &'static str,
    pub network_adapter: &'static str,
    pub autostart: &'static str,
    pub auto_accept: &'static str,
    pub auto_update: &'static str,
    pub check_updates_now: &'static str,
    pub mode_label: &'static str,
    pub live_mode: &'static str,
    pub mock_mode: &'static str,
    pub mock_controls: &'static str,
    pub next_phase: &'static str,
    pub reset: &'static str,
    pub update_available: &'static str,
    pub update_now: &'static str,
    pub downloading_update: &'static str,
    pub footer_tray: &'static str,
    pub tray_toggle: &'static str,
    pub tray_quit: &'static str,
    pub port_in_use: &'static str,
}

pub fn tr(lang: Lang) -> Strings {
    match lang {
        Lang::De => Strings {
            waiting_for_lol: "Warte auf League Client...",
            waiting_sub: "Starte LoL oder aktiviere den Mock-Modus in den Einstellungen",
            league_connected: "League verbunden",
            phones_connected: "Verbundene Handys",
            pair_title: "MIT SMARTPHONE KOPPELN",
            copy_url: "URL kopieren",
            copied: "Kopiert!",
            new_pin: "Neuer PIN",
            pin_label: "Pairing-PIN",
            settings_title: "EINSTELLUNGEN",
            back: "← Zurück",
            language: "Sprache",
            network_adapter: "Netzwerk-Adapter",
            autostart: "Mit Windows starten (Autostart)",
            auto_accept: "Match automatisch annehmen (Auto-Accept)",
            auto_update: "Automatisch nach Updates suchen",
            check_updates_now: "Jetzt prüfen",
            mode_label: "Betriebsmodus",
            live_mode: "Live-Modus (League Client)",
            mock_mode: "Mock-Modus (Demo)",
            mock_controls: "Mock-Steuerung",
            next_phase: "Nächste Phase →",
            reset: "Reset",
            update_available: "Update verfügbar",
            update_now: "Jetzt updaten",
            downloading_update: "Lade Update herunter und starte neu...",
            footer_tray: "System-Tray aktiv • Rechtsklick auf Tray-Icon zum Beenden",
            tray_toggle: "Öffnen / Ausblenden",
            tray_quit: "Beenden",
            port_in_use: "Port 7420 ist bereits belegt! Läuft SummonerQueue schon im System-Tray?",
        },
        Lang::Fr => Strings {
            waiting_for_lol: "En attente du client League...",
            waiting_sub: "Lancez LoL ou activez le mode Démo dans les paramètres",
            league_connected: "League connecté",
            phones_connected: "Téléphones connectés",
            pair_title: "ASSOCIER UN SMARTPHONE",
            copy_url: "Copier l'URL",
            copied: "Copié !",
            new_pin: "Nouveau PIN",
            pin_label: "Code PIN",
            settings_title: "PARAMÈTRES",
            back: "← Retour",
            language: "Langue",
            network_adapter: "Adaptateur réseau",
            autostart: "Lancer avec Windows",
            auto_accept: "Accepter automatiquement (Auto-Accept)",
            auto_update: "Vérifier les mises à jour automatiquement",
            check_updates_now: "Vérifier",
            mode_label: "Mode",
            live_mode: "Mode Direct (Client League)",
            mock_mode: "Mode Démo (Mock)",
            mock_controls: "Contrôles Démo",
            next_phase: "Phase suivante →",
            reset: "Réinitialiser",
            update_available: "Mise à jour disponible",
            update_now: "Mettre à jour",
            downloading_update: "Téléchargement de la mise à jour...",
            footer_tray: "Zone de notification active • Clic droit pour quitter",
            tray_toggle: "Afficher / Masquer",
            tray_quit: "Quitter",
            port_in_use: "Le port 7420 est déjà utilisé ! SummonerQueue tourne-t-il déjà ?",
        },
        Lang::Es => Strings {
            waiting_for_lol: "Esperando al cliente de League...",
            waiting_sub: "Inicia LoL o activa el modo Demo en Ajustes",
            league_connected: "League conectado",
            phones_connected: "Móviles conectados",
            pair_title: "VINCULAR CON TELÉFONO",
            copy_url: "Copiar URL",
            copied: "¡Copiado!",
            new_pin: "Nuevo PIN",
            pin_label: "PIN de enlace",
            settings_title: "AJUSTES",
            back: "← Volver",
            language: "Idioma",
            network_adapter: "Adaptador de red",
            autostart: "Iniciar con Windows",
            auto_accept: "Aceptar partida automáticamente",
            auto_update: "Buscar actualizaciones automáticamente",
            check_updates_now: "Buscar ahora",
            mode_label: "Modo",
            live_mode: "Modo Real (Cliente League)",
            mock_mode: "Modo Demo (Mock)",
            mock_controls: "Controles Demo",
            next_phase: "Siguiente fase →",
            reset: "Reiniciar",
            update_available: "Actualización disponible",
            update_now: "Actualizar ahora",
            downloading_update: "Descargando actualización y reiniciando...",
            footer_tray: "Bandeja del sistema activa • Clic derecho para salir",
            tray_toggle: "Mostrar / Ocultar",
            tray_quit: "Salir",
            port_in_use: "¡El puerto 7420 ya está en uso! ¿SummonerQueue ya está abierto?",
        },
        Lang::En => Strings {
            waiting_for_lol: "Waiting for League Client...",
            waiting_sub: "Launch LoL or enable Mock Mode in Settings",
            league_connected: "League connected",
            phones_connected: "Connected phones",
            pair_title: "PAIR WITH SMARTPHONE",
            copy_url: "Copy URL",
            copied: "Copied!",
            new_pin: "New PIN",
            pin_label: "Pairing PIN",
            settings_title: "SETTINGS",
            back: "← Back",
            language: "Language",
            network_adapter: "Network Adapter",
            autostart: "Start with Windows",
            auto_accept: "Auto-Accept Ready Check",
            auto_update: "Automatically check for updates",
            check_updates_now: "Check now",
            mode_label: "Mode",
            live_mode: "Live Mode (League Client)",
            mock_mode: "Mock Mode (Demo)",
            mock_controls: "Mock Controls",
            next_phase: "Next Phase →",
            reset: "Reset",
            update_available: "Update available",
            update_now: "Update now",
            downloading_update: "Downloading update and restarting...",
            footer_tray: "System Tray active • Right-click tray icon to quit",
            tray_toggle: "Show / Hide",
            tray_quit: "Quit",
            port_in_use: "Port 7420 is already in use! Is SummonerQueue already running in tray?",
        },
    }
}
