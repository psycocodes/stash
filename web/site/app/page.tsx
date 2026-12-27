import { redirect } from "next/navigation";

// The landing page is plain files in public/landing, so the same folder also publishes as an artifact.
export default function Home() {
  redirect("/landing/index.html");
}
