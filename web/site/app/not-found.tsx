import type { Metadata } from "next";
import { Lost } from "./lost";
import { Mark } from "./mark";

export const metadata: Metadata = { title: "Dead link: stash" };

export default function NotFound() {
  return (
    <main className="lost">
      {/* a plain link: the home page starts its engines on a full load */}
      <a className="brand" href="/" aria-label="stash, home"><Mark />stash</a>
      <div className="scene">
        <div className="giant" aria-hidden="true">404</div>
        <Lost />
      </div>
      <h1>Dead link.</h1>
      <p>There is nothing at this address.</p>
      <a className="btn" href="/">Back to stash</a>
    </main>
  );
}
