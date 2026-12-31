import type { Metadata, Viewport } from "next";
import { SITE } from "./facts";
import "./landing.css";

const title = "stash: the whole internet, one folder";

export const metadata: Metadata = {
  metadataBase: new URL(SITE),
  title,
  description: "Share or paste a link from any of more than a hundred sites. stash saves the file on your own device and puts it where it belongs.",
  openGraph: { title },
};

export const viewport: Viewport = { themeColor: [{ media: "(prefers-color-scheme: light)", color: "#F3F1EC" }, { media: "(prefers-color-scheme: dark)", color: "#0B0B0C" }] };

export default function RootLayout({ children }: LayoutProps<"/">) {
  return (
    <html lang="en" suppressHydrationWarning>
      <body>
        {/* before the first paint, so a light system never sees a dark flash */}
        <script dangerouslySetInnerHTML={{ __html: "document.documentElement.classList.toggle('light',matchMedia('(prefers-color-scheme: light)').matches)" }} />
        {children}
      </body>
    </html>
  );
}
