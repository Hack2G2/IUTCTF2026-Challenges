const VICTIMES = [
  { nom: "Crousti'Pain", rancon: "2 BTC", statut: "en négotiation, conte a rebour : vendredi", paye: false },
  { nom: "Ministère des Flaques", rancon: "0,5 BTC", statut: "a payer (en gourde)", paye: true },
  { nom: "Désert Sec SARL", rancon: "1 verre d'eau", statut: "expiré, déshydraté", paye: false },
];

const PAIEMENTS = [
  { date: "lundi", de: "Ministère des Flaques", montant: "0,5 BTC (en gourde)", note: "valider par Kevin" },
  { date: "mardi", de: "?", montant: "3 graines de tournesol", note: "Kevin a accepter, on en parle plu" },
];

export default function Panel() {
  return (
    <>
      <section>
        <h2>Victimes récente</h2>
        <table>
          <thead>
            <tr><th>Victime</th><th>Rancon</th><th>Statut</th></tr>
          </thead>
          <tbody>
            {VICTIMES.map((v) => (
              <tr key={v.nom} className={v.paye ? "paye" : ""}>
                <td>{v.nom}</td><td>{v.rancon}</td><td>{v.statut}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </section>

      <section>
        <h2>Compta de Kevin (DAF)</h2>
        <table>
          <thead>
            <tr><th>Jour</th><th>De</th><th>Montant</th><th>Note</th></tr>
          </thead>
          <tbody>
            {PAIEMENTS.map((p) => (
              <tr key={p.date}>
                <td>{p.date}</td><td>{p.de}</td><td>{p.montant}</td><td>{p.note}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </section>

      <section className="todo">
        <h2>A faire</h2>
        <ul>
          <li>metre a jour les dépendences (non)</li>
          <li>ranger la clé du serveur ailleur que dans les variables d'environement (plus tard)</li>
          <li>s'idrater</li>
        </ul>
      </section>
    </>
  );
}
