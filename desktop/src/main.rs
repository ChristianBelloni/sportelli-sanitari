use shared::{
    credentials::{Credentials, User},
    models::{AreaClinica, Destinatario, Inadempimento, Priorita, Sportello, VisitaEsame},
};
use slint::{ModelRc, ToSharedString, VecModel};
use std::{rc::Rc, sync::Arc, thread::JoinHandle};
use tracing::{Instrument, info_span};

slint::include_modules!();

fn setup_contstants(constants: Constants<'_>) {
    constants.set_inad(ModelRc::new(Rc::new(VecModel::from(
        Inadempimento::list()
            .iter()
            .map(ToString::to_string)
            .map(From::from)
            .collect::<Vec<_>>(),
    ))));

    constants.set_area_clinica(ModelRc::new(Rc::new(VecModel::from(
        AreaClinica::list()
            .iter()
            .map(ToString::to_string)
            .map(From::from)
            .collect::<Vec<_>>(),
    ))));

    constants.set_visita_esame(ModelRc::new(Rc::new(VecModel::from(
        VisitaEsame::list()
            .iter()
            .map(ToString::to_string)
            .map(From::from)
            .collect::<Vec<_>>(),
    ))));

    constants.set_priorita(ModelRc::new(Rc::new(VecModel::from(
        Priorita::list()
            .iter()
            .map(ToString::to_string)
            .map(From::from)
            .collect::<Vec<_>>(),
    ))));

    constants.set_destinatario(ModelRc::new(Rc::new(VecModel::from(
        Destinatario::list()
            .iter()
            .map(ToString::to_string)
            .map(From::from)
            .collect::<Vec<_>>(),
    ))));
}

pub fn main() {
    tracing_subscriber::fmt().init();
    let window = MainWindow::new().unwrap();

    window.set_sportello(Sportello::BaiaDeRe.to_shared_string());
    let ui = window.as_weak();

    let (tx, rx) = kanal::unbounded();

    let (updates, handle) = run_application(rx);

    std::thread::spawn(move || {
        let span = info_span!("ui-frontend");
        let _guard = span.enter();
        for update in updates {
            tracing::info!("msg {update:?}");
            let ui = ui.clone();
            slint::invoke_from_event_loop(move || match update {
                StateUpdate::LoginResult(r) => ui.unwrap().set_is_logged(r.is_some()),
            })
            .unwrap();
        }
    });

    window.on_login({
        let tx = tx.clone();

        move |username, password| {
            tx.send(Message::Login {
                username: username.to_string(),
                password: password.to_string(),
            })
            .unwrap();
        }
    });

    let constants = window.global::<Constants>();

    setup_contstants(constants);

    window.run().unwrap();
    tx.close();

    handle.join().unwrap();
}

#[derive(Debug, Clone)]
pub enum Message {
    Login { username: String, password: String },
}

#[derive(Debug, Clone)]
pub enum StateUpdate {
    LoginResult(Option<User>),
}

fn run_application(rx: kanal::Receiver<Message>) -> (kanal::Receiver<StateUpdate>, JoinHandle<()>) {
    let rx = rx.to_async();

    let (state_tx, state_rx) = kanal::unbounded();
    let state_tx = state_tx.to_async();

    let cookie_store = if let Ok(file) =
        std::fs::File::open("cookies.json").map(std::io::BufReader::new)
    {
        cookie_store::serde::json::load(file).unwrap_or(reqwest_cookie_store::CookieStore::new())
    } else {
        reqwest_cookie_store::CookieStore::new()
    };
    let cookie_store = reqwest_cookie_store::CookieStoreMutex::new(cookie_store);
    let cookie_store = Arc::new(cookie_store);

    let client = reqwest::Client::builder()
        .cookie_provider(cookie_store.clone())
        .build()
        .unwrap();

    let handle = std::thread::spawn(move || {
        let span = info_span!("ui-backend");
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
            .block_on(
                async move {
                    state_tx
                        .send(StateUpdate::LoginResult(me(&client).await))
                        .await
                        .unwrap();
                    while let Ok(next) = rx.recv().await {
                        tracing::info!("msg {next:?}");
                        match next {
                            Message::Login { username, password } => {
                                let result = login(&client, username, password).await;
                                state_tx
                                    .send(StateUpdate::LoginResult(result))
                                    .await
                                    .unwrap();
                            }
                        }
                    }

                    tokio::task::spawn_blocking(move || {
                        let mut writer = std::io::BufWriter::new(
                            std::fs::OpenOptions::new()
                                .write(true)
                                .create(true)
                                .truncate(true)
                                .open("cookies.json")
                                .unwrap(),
                        );

                        cookie_store::serde::json::save(&cookie_store.lock().unwrap(), &mut writer)
                            .unwrap();
                    });
                }
                .instrument(span),
            );
    });

    (state_rx, handle)
}

async fn me(client: &reqwest::Client) -> Option<User> {
    client
        .post("http://localhost:3000/me")
        .send()
        .await
        .ok()?
        .json()
        .await
        .ok()
}

async fn login(client: &reqwest::Client, username: String, password: String) -> Option<User> {
    client
        .post("http://localhost:3000/login")
        .form(&Credentials { username, password })
        .send()
        .await
        .ok()?
        .json()
        .await
        .ok()
}
