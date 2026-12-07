import type { Metadata } from "next";
import "./globals.css";

export const metadata: Metadata = {
  title: "Konneva — campus Wi-Fi that stays connected",
  description:
    "Konneva is a quiet Windows tray app that signs you in to the Sophos captive portal and recovers when the session expires.",
  icons: { icon: "/konneva-icon.png" },
  openGraph: {
    title: "Konneva — campus Wi-Fi that stays connected",
    description:
      "A quiet Windows tray app for Sophos captive-portal Wi-Fi. Unsigned pilot.",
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
