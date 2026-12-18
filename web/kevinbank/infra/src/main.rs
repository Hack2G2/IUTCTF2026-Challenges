//! KevinBank — la banque du crew Stay Hydrated.
//!
//! « Après le Go, on passe au Rust. Zéro `unsafe`, le compilateur garantit la
//! sécurité. Si ça compile, c'est que c'est bon. » — le stagiaire

use std::collections::HashMap;
use std::env;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex, MutexGuard};

use axum::{
    Form, Router,
    extract::{Query, State},
    http::{HeaderMap, StatusCode, header},
    response::{Html, IntoResponse, Redirect, Response},
    routing::{get, post},
};
use rand::Rng;
use serde::Deserialize;

const SOLDE_INITIAL: u64 = 100;
const MAX_COMPTES: usize = 50;
const PRIX_COFFRE: u64 = 1_000_000;

struct Compte {
    mdp: String,
    solde: u64,
    graines: u64,
    dorees: u64,
    coffre: bool,
    recus: Vec<String>,
}

struct Banque {
    comptes: HashMap<String, Compte>,
    sessions: HashMap<String, String>,
    journal: Vec<String>,
}

struct App {
    banque: Mutex<Banque>,
    recus: PathBuf,
    flag2: String,
    flag3: String,
}

/// Verrouille la banque.
/// « ça plantait avec PoisonError après un panic, j'ai mis into_inner,
/// maintenant ça plante plus jamais » — le stagiaire
fn verrou(app: &App) -> MutexGuard<'_, Banque> {
    app.banque.lock().unwrap_or_else(|e| e.into_inner())
}

fn h(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn pseudo_valide(p: &str) -> bool {
    (3..=16).contains(&p.len())
        && p.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_')
}

fn session(headers: &HeaderMap) -> Option<String> {
    let cookies = headers.get(header::COOKIE)?.to_str().ok()?;
    cookies
        .split(';')
        .filter_map(|c| c.trim().strip_prefix("session="))
        .next()
        .map(str::to_owned)
}

fn utilisateur(app: &App, headers: &HeaderMap) -> Option<String> {
    let jeton = session(headers)?;
    verrou(app).sessions.get(&jeton).cloned()
}

fn ecrire_recu(app: &App, b: &mut Banque, pseudo: &str, texte: &str) {
    let Some(c) = b.comptes.get_mut(pseudo) else { return };
    let nom = format!("{}-{}.txt", pseudo, c.recus.len() + 1);
    if fs::write(app.recus.join(&nom), texte).is_ok() {
        c.recus.push(nom);
    }
}

/// Journal d'audit des virements. Le mémo est tronqué à 140 octets
/// « comme un tweet ».
fn journaliser(b: &mut Banque, de: &str, a: &str, montant: u64, memo: &str) {
    let memo = if memo.len() > 140 { &memo[..140] } else { memo };
    b.journal.push(format!("{de} -> {a} : {montant} gouttes ({memo})"));
}

const STYLE: &str = r#"<style>
:root{--navy:#0a1022;--cyan:#3fe8ff;--dim:#7f8db3}
body{font-family:ui-monospace,"DejaVu Sans Mono",monospace;max-width:46rem;margin:2rem auto;padding:0 1rem;background:var(--navy);color:#e6f6ff}
h1{letter-spacing:.08em;text-shadow:0 0 12px var(--cyan);margin-bottom:.2rem}
.sous{color:var(--cyan);margin-top:0}
form,.cadre{border:1px solid var(--cyan);border-radius:8px;padding:1rem;margin:1rem 0;box-shadow:inset 0 0 18px rgba(63,232,255,.12)}
input,select{background:#111a36;color:#e6f6ff;border:1px solid var(--dim);border-radius:4px;padding:.4rem;font:inherit}
button{background:var(--cyan);color:var(--navy);border:0;border-radius:4px;padding:.4rem .9rem;font:inherit;font-weight:bold;cursor:pointer}
a{color:var(--cyan)} .msg{color:var(--cyan)} .flag{color:#ffd84d;font-weight:bold}
footer{color:var(--dim);font-size:.8rem;margin-top:2rem}
</style>"#;

fn page(corps: &str) -> Html<String> {
    Html(format!(
        "<!doctype html><html lang=\"fr\"><head><meta charset=\"utf-8\"><title>KevinBank</title>{STYLE}</head><body>\
         <h1>💧 KEVINBANK</h1><p class=\"sous\">la banque du crew. écrite en Rust, donc securisé.</p>\
         {corps}<footer>Stay Hydrated crew · zéro unsafe · pensé a boire de l'eau</footer></body></html>"
    ))
}

fn accueil_html(msg: &str) -> Html<String> {
    page(&format!(
        "<p class=\"msg\">{}</p>\
         <form method=\"post\" action=\"/inscription\"><b>Ouvrir un compte</b> ({SOLDE_INITIAL} gouttes offertes)<br><br>\
         <input name=\"pseudo\" placeholder=\"pseudo (a-z, 0-9, _)\" required> <input name=\"mdp\" type=\"password\" placeholder=\"mot de passe\" required> <button>Créé</button></form>\
         <form method=\"post\" action=\"/connexion\"><b>Connexion</b><br><br>\
         <input name=\"pseudo\" placeholder=\"pseudo\" required> <input name=\"mdp\" type=\"password\" placeholder=\"mot de passe\" required> <button>Entré</button></form>",
        h(msg)
    ))
}

fn banque_html(app: &App, b: &Banque, moi: &str, msg: &str) -> Html<String> {
    let c = &b.comptes[moi];
    let mut bonus = String::new();
    if c.dorees >= 1000 {
        bonus += &format!("<p class=\"flag\">Club des graines dorées : {}</p>", h(&app.flag2));
    }
    if c.coffre {
        bonus += &format!("<p class=\"flag\">Le coffre de Kevin s'ouvre : {}</p>", h(&app.flag3));
    }
    let recus: String = c
        .recus
        .iter()
        .rev()
        .take(10)
        .map(|r| format!("<li><a href=\"/recu?fichier={0}\">{0}</a></li>", h(r)))
        .collect();
    page(&format!(
        "<p>Connecté : <b>{}</b> · <a href=\"/deconnexion\">déconnexion</a></p><p class=\"msg\">{}</p>\
         <div class=\"cadre\">Solde : <b>{} gouttes</b><br>Graines : {} · Graines dorées : {} · Coffre : {}</div>{bonus}\
         <form method=\"post\" action=\"/virement\"><b>Virement</b><br><br>\
         <input name=\"destinataire\" placeholder=\"destinataire\" required> <input name=\"montant\" placeholder=\"montant\" required><br><br>\
         <input name=\"memo\" placeholder=\"mémo (140 caractères max)\" maxlength=\"140\" size=\"50\"> <button>Envoyé</button></form>\
         <form method=\"post\" action=\"/achat\"><b>Boutique</b><br><br>\
         <select name=\"article\"><option value=\"graines\">Graines (3 gouttes)</option><option value=\"dorees\">Graines dorées (7 000 gouttes)</option>\
         <option value=\"coffre\">Le coffre de Kevin (1 000 000 gouttes)</option></select> \
         <input name=\"quantite\" value=\"1\" size=\"10\"> <button>Acheté</button></form>\
         <div class=\"cadre\"><b>Mes reçus</b><ul>{recus}</ul></div>",
        h(moi),
        h(msg),
        c.solde,
        c.graines,
        c.dorees,
        if c.coffre { "ouvert" } else { "fermé" }
    ))
}

#[derive(Deserialize)]
struct Identifiants {
    pseudo: String,
    mdp: String,
}

#[derive(Deserialize)]
struct VirementForm {
    destinataire: String,
    montant: String,
    #[serde(default)]
    memo: String,
}

#[derive(Deserialize)]
struct AchatForm {
    article: String,
    quantite: String,
}

#[derive(Deserialize)]
struct RecuQuery {
    fichier: String,
}

fn connecter(b: &mut Banque, pseudo: &str) -> Response {
    let jeton: String = (0..32)
        .map(|_| format!("{:x}", rand::thread_rng().gen_range(0..16)))
        .collect();
    b.sessions.insert(jeton.clone(), pseudo.to_owned());
    (
        [(header::SET_COOKIE, format!("session={jeton}; HttpOnly; Path=/; SameSite=Lax"))],
        Redirect::to("/banque"),
    )
        .into_response()
}

async fn accueil(State(app): State<Arc<App>>, headers: HeaderMap) -> Response {
    if utilisateur(&app, &headers).is_some() {
        return Redirect::to("/banque").into_response();
    }
    accueil_html("").into_response()
}

async fn inscription(State(app): State<Arc<App>>, Form(f): Form<Identifiants>) -> Response {
    if !pseudo_valide(&f.pseudo) || f.pseudo == "kevin" {
        return accueil_html("pseudo invalide (3 à 16 caractères a-z, 0-9, _).").into_response();
    }
    let mut b = verrou(&app);
    if b.comptes.contains_key(&f.pseudo) {
        return accueil_html("pseudo déjà pris.").into_response();
    }
    if b.comptes.len() >= MAX_COMPTES {
        return accueil_html("trop de comptes. la RAM coûte cher.").into_response();
    }
    b.comptes.insert(
        f.pseudo.clone(),
        Compte { mdp: f.mdp, solde: SOLDE_INITIAL, graines: 0, dorees: 0, coffre: false, recus: vec![] },
    );
    connecter(&mut b, &f.pseudo)
}

async fn connexion(State(app): State<Arc<App>>, Form(f): Form<Identifiants>) -> Response {
    let mut b = verrou(&app);
    match b.comptes.get(&f.pseudo) {
        Some(c) if c.mdp == f.mdp => connecter(&mut b, &f.pseudo),
        _ => accueil_html("pseudo ou mot de passe incorrect.").into_response(),
    }
}

async fn deconnexion(State(app): State<Arc<App>>, headers: HeaderMap) -> Response {
    if let Some(j) = session(&headers) {
        verrou(&app).sessions.remove(&j);
    }
    Redirect::to("/").into_response()
}

async fn banque(State(app): State<Arc<App>>, headers: HeaderMap) -> Response {
    let Some(moi) = utilisateur(&app, &headers) else { return Redirect::to("/").into_response() };
    let b = verrou(&app);
    banque_html(&app, &b, &moi, "").into_response()
}

async fn virement(State(app): State<Arc<App>>, headers: HeaderMap, Form(f): Form<VirementForm>) -> Response {
    let Some(moi) = utilisateur(&app, &headers) else { return Redirect::to("/").into_response() };
    let mut b = verrou(&app);
    let dest = f.destinataire.trim().to_owned();
    let montant: u64 = match f.montant.trim().parse() {
        Ok(m) if m > 0 && m <= 1_000_000_000 => m,
        _ => return banque_html(&app, &b, &moi, "montant invalide.").into_response(),
    };
    if dest == moi {
        return banque_html(&app, &b, &moi, "pas de virement à soi-même, petit malin.").into_response();
    }
    if !b.comptes.contains_key(&dest) {
        return banque_html(&app, &b, &moi, "destinataire inconnu.").into_response();
    }

   b.comptes.get_mut(&dest).unwrap().solde += montant;
    journaliser(&mut b, &moi, &dest, montant, &f.memo);

    if b.comptes[&moi].solde < montant {
        b.comptes.get_mut(&dest).unwrap().solde -= montant;
        return banque_html(&app, &b, &moi, "solde insuffisant, virement annulé.").into_response();
    }
    b.comptes.get_mut(&moi).unwrap().solde -= montant;

    ecrire_recu(&app, &mut b, &moi, &format!("Virement de {montant} gouttes à {dest}.\n"));
    ecrire_recu(&app, &mut b, &dest, &format!("Virement de {montant} gouttes reçu de {moi}.\n"));
    banque_html(&app, &b, &moi, "virement effectué.").into_response()
}

async fn achat(State(app): State<Arc<App>>, headers: HeaderMap, Form(f): Form<AchatForm>) -> Response {
    let Some(moi) = utilisateur(&app, &headers) else { return Redirect::to("/").into_response() };
    let mut b = verrou(&app);

    if f.article == "coffre" {
       let c = b.comptes.get_mut(&moi).unwrap();
        if c.coffre {
            return banque_html(&app, &b, &moi, "le coffre est déjà à vous.").into_response();
        }
        if c.solde < PRIX_COFFRE {
            return banque_html(&app, &b, &moi, "solde insuffisant pour le coffre.").into_response();
        }
        c.solde -= PRIX_COFFRE;
        c.coffre = true;
        ecrire_recu(&app, &mut b, &moi, "Achat : le coffre de Kevin.\n");
        return banque_html(&app, &b, &moi, "coffre acheté !").into_response();
    }

    let prix: u32 = match f.article.as_str() {
        "graines" => 3,
        "dorees" => 7_000,
        _ => return banque_html(&app, &b, &moi, "article inconnu.").into_response(),
    };
    let quantite: u32 = match f.quantite.trim().parse() {
        Ok(q) if q > 0 && q <= 1_000_000_000 => q,
        _ => return banque_html(&app, &b, &moi, "quantité invalide (1 à 1 milliard).").into_response(),
    };
    let total = prix * quantite;

    let c = b.comptes.get_mut(&moi).unwrap();
    if total as u64 > c.solde {
        return banque_html(&app, &b, &moi, "solde insuffisant.").into_response();
    }
    c.solde -= total as u64;
    if prix == 3 {
        c.graines += quantite as u64;
    } else {
        c.dorees += quantite as u64;
    }
    ecrire_recu(&app, &mut b, &moi, &format!("Achat : {quantite} x {} pour {total} gouttes.\n", f.article));
    banque_html(&app, &b, &moi, "achat effectué.").into_response()
}

async fn recu(State(app): State<Arc<App>>, headers: HeaderMap, Query(q): Query<RecuQuery>) -> Response {
    if utilisateur(&app, &headers).is_none() {
        return Redirect::to("/").into_response();
    }
   if q.fichier.contains("..") || !q.fichier.ends_with(".txt") {
        return (StatusCode::FORBIDDEN, "bien essayé.").into_response();
    }
    let chemin = app.recus.join(&q.fichier);
    match fs::read_to_string(&chemin) {
        Ok(t) => ([(header::CONTENT_TYPE, "text/plain; charset=utf-8")], t).into_response(),
        Err(_) => (StatusCode::NOT_FOUND, "reçu introuvable.").into_response(),
    }
}

/// Étape 1 : range les flags, puis relance le serveur avec un environnement
/// vide, pour que les flags ne restent pas dans /proc/self/environ.
fn preparer(data: &Path) {
    let lire = |n: &str| env::var(n).unwrap_or_else(|_| panic!("{n} n'est pas défini"));
    let (f1, f2, f3) = (lire("FLAG_1"), lire("FLAG_2"), lire("FLAG_3"));
    fs::create_dir_all(data.join("recus")).expect("création de data/recus");
    fs::write(data.join("flag1.txt"), format!("{f1}\n")).expect("écriture du flag 1");
    let secrets = data.join(".secrets");
    fs::write(&secrets, format!("{f2}\n{f3}\n")).expect("écriture des secrets");
    fs::set_permissions(&secrets, fs::Permissions::from_mode(0o400)).ok();

    let moi = env::current_exe().expect("chemin du binaire");
    let err = Command::new(moi)
        .env_clear()
        .env("KB_DATA", data)
        .env("PORT", env::var("PORT").unwrap_or_else(|_| "8080".into()))
        .exec();
    panic!("relance impossible : {err}");
}

#[tokio::main]
async fn main() {
   let data = PathBuf::from(env::var("KB_DATA").unwrap_or_else(|_| "/tmp/kevinbank".into()));
    if env::var_os("FLAG_1").is_some() {
        preparer(&data);
    }
   let secrets = data.join(".secrets");
    let contenu = fs::read_to_string(&secrets).expect("secrets introuvables");
    fs::remove_file(&secrets).expect("suppression des secrets");
    let mut lignes = contenu.lines();
    let (flag2, flag3) = (lignes.next().unwrap_or_default().to_owned(), lignes.next().unwrap_or_default().to_owned());

    let app = Arc::new(App {
        banque: Mutex::new(Banque { comptes: HashMap::new(), sessions: HashMap::new(), journal: vec![] }),
        recus: data.join("recus"),
        flag2,
        flag3,
    });

    let routes = Router::new()
        .route("/", get(accueil))
        .route("/inscription", post(inscription))
        .route("/connexion", post(connexion))
        .route("/deconnexion", get(deconnexion))
        .route("/banque", get(banque))
        .route("/virement", post(virement))
        .route("/achat", post(achat))
        .route("/recu", get(recu))
        .with_state(app);

    let port = env::var("PORT").unwrap_or_else(|_| "8080".into());
    let ecoute = tokio::net::TcpListener::bind(format!("0.0.0.0:{port}")).await.expect("écoute");
    println!("KevinBank écoute sur le port {port}");
   let arret = async {
        use tokio::signal::unix::{SignalKind, signal};
        signal(SignalKind::terminate()).expect("signal").recv().await;
    };
    axum::serve(ecoute, routes).with_graceful_shutdown(arret).await.expect("serveur");
}

#[cfg(test)]
mod tests {
    /// « les tests passent » — le stagiaire
    #[test]
    fn total_boutique() {
        let prix: u32 = 7_000;
        assert_eq!(prix * 1, 7_000);
        assert_eq!(prix * 10, 70_000);
        assert_eq!(prix * 1_000, 7_000_000);
    }
}
