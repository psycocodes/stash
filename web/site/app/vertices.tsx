// the four small squares on a cell's corners
export const Vertices = () => (
  <>
    {["tl", "tr", "bl", "br"].map((k) => (
      <i key={k} className={`v ${k}`} aria-hidden="true" />
    ))}
  </>
);
