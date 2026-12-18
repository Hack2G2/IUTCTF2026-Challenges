import { Elysia, t } from "elysia";
import { bearer } from "@elysiajs/bearer";
import { openapi } from "@elysiajs/openapi";

const FLAG = process.env.FLAG;
if (!FLAG) {
  console.error("FLAG manquante : elle est définie par ENV FLAG dans le Dockerfile");
  process.exit(1);
}
const ADMIN_TOKEN = crypto.randomUUID();

const securise = { security: [{ bearer: [] }] };

const victimes = [
  { nom: "Crousti'Pain", rancon: "2 BTC", statut: "en négotiation, conte a rebour : vendredi" },
  { nom: "Ministère des Flaques", rancon: "0,5 BTC", statut: "a payer (en gourde)" },
  { nom: "Désert Sec SARL", rancon: "1 verre d'eau", statut: "expiré, déshydraté" },
];
const paiements = [
  { jour: "lundi", de: "Ministère des Flaques", montant: "0,5 BTC (en gourde)", valide_par: "Kevin" },
  { jour: "mardi", de: "?", montant: "3 graines de tournesol", valide_par: "Kevin" },
];

const api = new Elysia({ prefix: "/api" })
  .get("/health", () => ({ status: "hydraté" }), {
    detail: { summary: "État du serveur", tags: ["système"] },
  })
  .get(
    "/debug/config",
    () => ({
      env: "production",
      version: "0.4.2-stagiaire",
      admin_token: ADMIN_TOKEN,
      note: "pense a enlevé cette route avant la prod",
    }),
    {
      detail: {
        summary: "Configuration (debug)",
        description: "Route interne. Protéger comme les autres, tkt.",
        tags: ["système"],
        ...securise,
      },
    },
  )
  .use(bearer())
  .onBeforeHandle(({ bearer, status }) => {
    if (bearer !== ADMIN_TOKEN) return status(401, { erreur: "jeton invalide. buvé de l'eau." });
  })
  .get("/victimes", () => victimes, {
    detail: { summary: "Liste des victime", tags: ["business"], ...securise },
  })
  .get("/paiements", () => paiements, {
    detail: { summary: "Compta de Kevin (DAF)", tags: ["business"], ...securise },
  })
  .post(
    "/paiements",
    ({ body }) => {
      paiements.push({ ...body, valide_par: "Kevin" });
      return { ok: true };
    },
    {
      body: t.Object({ jour: t.String(), de: t.String(), montant: t.String() }),
      detail: { summary: "Enregistrer un paiment", tags: ["business"], ...securise },
    },
  )
  .get("/coffre", () => ({ contenu: FLAG }), {
    detail: { summary: "Le coffre de Kevin", tags: ["business"], ...securise },
  });

new Elysia()
  .use(
    openapi({
      scalar: { version: "1.85.0" },
      documentation: {
        info: {
          title: "API du crew Stay Hydrated",
          version: "0.4.2-stagiaire",
          description: "API interne du crew. Toutes les routes sont protéger par jeton (normalement).",
        },
        components: {
          securitySchemes: { bearer: { type: "http", scheme: "bearer" } },
        },
      },
    }),
  )
  .get("/", ({ redirect }) => redirect("/openapi"), { detail: { hide: true } })
  .use(api)
  .listen({ hostname: "0.0.0.0", port: 3000 });

process.on("SIGTERM", () => process.exit(0));
