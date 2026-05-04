import type { Metadata } from "next";
import "./globals.css";

export const metadata: Metadata = {
  title: "Vela Protocol",
  description: "Decentralized lending & algorithmic stablecoin on Stellar",
};

export default function RootLayout({ children }: { children: React.ReactNode }) {
  return (
    <html lang="en">
      <body>
        <header>
          <nav>
            <span className="logo">⚡ Vela Protocol</span>
            <span className="tagline">Testnet</span>
          </nav>
        </header>
        <main>{children}</main>
      </body>
    </html>
  );
}
