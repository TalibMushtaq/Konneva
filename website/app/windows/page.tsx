import type { Metadata } from "next";
import { SiteFooter } from "@/components/SiteFooter";
import { SiteHeader } from "@/components/SiteHeader";
import { WindowsGuide } from "@/components/guides/WindowsGuide";

export const metadata: Metadata = {
  title: "Konneva for Windows — install guide",
  description:
    "Download the Konneva Windows 11 installer and follow the five-step setup: verify, install, save your campus login and start monitoring.",
};

export default function WindowsPage() {
  return (
    <div className="page">
      <SiteHeader />
      <main className="guide">
        <WindowsGuide />
      </main>
      <SiteFooter />
    </div>
  );
}
