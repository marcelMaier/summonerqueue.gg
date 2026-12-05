# SummonerQueue WebSocket Protocol (v1)

Die Kommunikation zwischen **Desktop (`desktop/`)** und **Mobile (`mobile/`)** läuft über eine einzelne WebSocket-Verbindung:

```text
ws://<host>:7420/ws?token=<pairing_token>
```

Alle Nachrichten sind JSON-kodiert mit einem `type`-Diskriminator (`snake_case`).

---

## Server → Client (`ServerMessage`)

### `state_sync`
Wird sofort nach dem Verbinden sowie bei jeder Zustandsänderung (LCU-Event oder Mock-Schritt) gesendet.

```json
{
  "type": "state_sync",
  "state": {
    "mode": "live",
    "lcuConnected": true,
    "autoAccept": false,
    "phase": "Lobby",
    "summoner": {
      "displayName": "Player",
      "tagLine": "EUW",
      "profileIconId": 29,
      "summonerLevel": 142
    },
    "friends": [],
    "lobby": null,
    "matchmaking": null,
    "readyCheck": null,
    "champSelect": null,
    "runePages": []
  }
}
```

### `toast`
Kurzfristige Rückmeldung für die Mobile-UI (z. B. Fehler oder Bestätigung).

```json
{
  "type": "toast",
  "level": "info",
  "message": "Einladung gesendet"
}
```

---

## Client → Server (`ClientCommand`)

| `type` | Felder | Beschreibung |
| :--- | :--- | :--- |
| `set_auto_accept` | `enabled: boolean` | Auto-Accept umschalten |
| `create_lobby` | `queueId: number` | Lobby erstellen (`400` Draft, `420` Solo/Duo, `440` Flex) |
| `leave_lobby` | – | Aktuelle Lobby verlassen |
| `set_positions` | `firstPreference: string`, `secondPreference: string` | Rollen setzen (`TOP`, `JUNGLE`, `MIDDLE`, `BOTTOM`, `UTILITY`, `FILL`) |
| `invite_friend` | `puuid: string`, `gameName: string` | Freund in die Lobby einladen |
| `start_queue` | – | Matchmaking starten |
| `cancel_queue` | – | Matchmaking abbrechen |
| `accept_ready_check` | – | Match annehmen |
| `decline_ready_check` | – | Match ablehnen |
| `hover_champion` | `actionId: number`, `championId: number` | Champion vorwählen (Hover) |
| `lock_action` | `actionId: number`, `championId: number` | Ban oder Pick einloggen |
| `set_summoner_spells` | `spell1Id: number`, `spell2Id: number` | Summoner Spells ändern |
| `select_rune_page` | `pageId: number` | Aktive Runenseite wechseln |
| `mock_advance` | – | Im Mock-Modus in die nächste Phase springen |
| `mock_reset` | – | Im Mock-Modus zurück zur Startseite |
