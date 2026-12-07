import type { Metadata } from "next";
import "./globals.css";

export const metadata: Metadata = {
  title: "Konneva — campus Wi-Fi that stays connected",
  description:
    "Konneva signs you in to the Sophos captive portal on Windows, Omarchy/Arch and Android, then keeps the connection alive quietly.",
  icons: { icon: "/konneva-icon.png" },
  openGraph: {
    title: "Konneva — campus Wi-Fi that stays connected",
    description:
      "A quiet tray and notification app for Sophos captive-portal Wi-Fi on Windows, Omarchy/Arch and Android. Unsigned pilot.",
    type: "website",
  },
};

export default function RootLayout({ children }: { children: React.ReactNode }) {
  return (
    <html lang="en">
      <body>{children}</body>
    </html>
  );
}
