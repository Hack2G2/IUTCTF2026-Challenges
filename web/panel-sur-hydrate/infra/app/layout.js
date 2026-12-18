import "./globals.css";

export const metadata = {
  title: "Panel — Stay Hydrated crew",
  robots: { index: false, follow: false },
};

export default function RootLayout({ children }) {
  return (
    <html lang="fr">
      <body>
        <header>
          <span className="logo">💧</span>
          <div>
            <h1>STAY HYDRATED</h1>
            <p>pannel de gestion du crew · accés réservé (on a pas fait de loggin, c caché)</p>
          </div>
        </header>
        <main>{children}</main>
        <footer>
          © le stagiaire · v20251202
        </footer>
      </body>
    </html>
  );
}
