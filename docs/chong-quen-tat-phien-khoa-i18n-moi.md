# Chuoi i18n moi: chong quen tat phien (spec qt-v1)

Them vao `src/locales/en.json` (khoa goc) va `src/locales/pt-PT.json`. CHUA co ban `vi`: chu bo sung sau. Ban pt-PT lay nguyen ban nhap trong spec, can nguoi ban ngu ra soat.

Cot `Trang thai`: `dung` = da dung trong giao dien; `dung (Rust)` = chuoi do Rust (thong bao he thong, khay) goi; `CHUA dung` = co khoa nhung tinh nang chua lam.

| Khoa | en | pt-PT | Trang thai |
|---|---|---|---|
| `guard.prompt.title` | Still recording? | Ainda está a gravar? | dung |
| `guard.prompt.body.silent` | Nothing has been heard for {minutes} min. | Não se ouve nada há {minutes} min. | dung |
| `guard.prompt.body.noise` | There has been sound for {minutes} min, but no speech was recognised. | Há som há {minutes} min, mas não foi reconhecida fala. | dung |
| `guard.prompt.countdown` | Recording stops in {seconds} s if you do not answer. | A gravação para em {seconds} s se não responder. | dung |
| `guard.prompt.keep` | Keep recording | Continuar a gravar | dung |
| `guard.prompt.stop` | Stop now | Parar agora | dung |
| `guard.prompt.autoclosed` | Speech detected. Recording continues. | Fala detetada. A gravação continua. | dung |
| `guard.notif.title` | Still recording? | Ainda está a gravar? | dung (Rust) |
| `guard.notif.body` | Recording stops in {seconds} s. Click to answer. | A gravação para em {seconds} s. Clique para responder. | dung (Rust) |
| `guard.tray.attention` | Answer needed: {seconds} s left | Resposta necessária: faltam {seconds} s | dung (Rust) |
| `guard.s01.banner` | Still recording? {seconds} s | Ainda a gravar? {seconds} s | dung |
| `guard.end.idle` | Stopped automatically after {minutes} min of silence | Parada automaticamente após {minutes} min de silêncio | dung |
| `guard.end.notif` | Recording stopped after {minutes} min without speech. | Gravação parada após {minutes} min sem fala. | dung (Rust) |
| `guard.end.resume` | Record again | Gravar novamente | dung |
| `guard.settings.title` | Auto-stop on silence | Paragem automática por silêncio | dung |
| `guard.settings.desc` | Stops recording when nobody speaks for a while, so a forgotten session does not keep running. | Para a gravação quando ninguém fala durante algum tempo, para que uma sessão esquecida não continue a decorrer. | dung |
| `guard.settings.after` | Stop after | Parar após | dung |
| `guard.settings.minutes` | {n} min | {n} min | dung |
| `guard.settings.off` | Off | Desligado | dung |
| `guard.settings.channel.on` | System notifications: on | Notificações do sistema: ativadas | dung |
| `guard.settings.channel.off` | System notifications: off. The warning will only appear in the app window, the tray icon and the taskbar. | Notificações do sistema: desativadas. O aviso só aparece na janela da aplicação, no ícone da bandeja e na barra de tarefas. | dung |
| `guard.settings.clamped` | Your saved value was above the limit for account mode. Using 30 min. | O valor guardado excedia o limite do modo de conta. A usar 30 min. | dung (khoa MOI ngoai spec) |
| `guard.off.confirm.title` | Turn off auto-stop? | Desligar a paragem automática? | dung |
| `guard.off.confirm.body` | If you forget to stop, recording continues and every minute is billed to your Soniox account. Nothing else will stop it. | Se se esquecer de parar, a gravação continua e cada minuto é cobrado na sua conta Soniox. Nada mais a vai parar. | dung |
| `guard.off.confirm.ok` | Turn off | Desligar | dung |
| `guard.off.confirm.cancel` | Cancel | Cancelar | dung |
| `guard.off.chip` | Auto-stop: off | Paragem automática: desligada | dung |
| `guard.pause.nobill` | Pausing is not billed by Soniox | A pausa não é cobrada pela Soniox | dung (AC-QT05.2, nut Tam dung, qt-v2) |
| `guard.pause.hint` | Paused. No audio is being sent. | Em pausa. Não está a ser enviado áudio. | CHƯA dung (AC-QT05 chua lam) |
| `guard.pause.released` | Paused session closed after {minutes} min. Press Record to start again. | Sessão em pausa fechada após {minutes} min. Prima Gravar para recomeçar. | CHƯA dung (AC-QT05.4 chua lam) |
| `guard.renew.title` | Keep recording for another hour? | Continuar a gravar mais uma hora? | dung |
| `guard.renew.body` | This session is about to end and nothing has been heard for {minutes} min. | Esta sessão está prestes a terminar e não se ouve nada há {minutes} min. | dung |
| `guard.renew.keep` | Extend by 1 hour | Prolongar por 1 hora | dung |
| `guard.renew.stop` | Stop recording | Parar a gravação | dung |
| `guard.end.renewDeclined` | Stopped: the session was not extended | Parada: a sessão não foi prolongada | dung |

## Khong them

- Nhom `guard.cap.*` va `guard.end.cap` (spec muc 10.4, lop 3 han muc): thuoc phia may chu, chua lam, nen chua them khoa.
- Tong cong 35 khoa moi moi ngon ngu (34 cua qt-v1 + `guard.pause.nobill` cua qt-v2).
