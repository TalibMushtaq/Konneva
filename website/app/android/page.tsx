import type { Metadata } from "next";
import { SiteFooter } from "@/components/SiteFooter";
import { SiteHeader } from "@/components/SiteHeader";
import { AndroidGuide } from "@/components/guides/AndroidGuide";

export const metadata: Metadata = {
  title: "Konneva for Android — install guide",
  description:
    "Sideload the Konneva Android pilot APK, grant background permissions, save your campus login and start the foreground service.",
};

export default function AndroidPage() {
  return (
    <div className="page">
      <SiteHeader />
      <main className="guide">
        <AndroidGuide />
      </main>
      <SiteFooter />
    </div>
  );
}
