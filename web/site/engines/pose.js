// Where a 3D object is on screen, in terms another camera can copy exactly: its middle in page pixels, pixels per unit (S),
// focal length in pixels (B) and its turn as the camera sees it. The arrow moves between three scenes on this.
import { Quaternion, Vector3 } from "three";
const p = new Vector3(), s = new Vector3(), q = new Quaternion(), c = new Quaternion();
export function poseOf(obj, cam, r) {
  obj.updateWorldMatrix(true, false);
  cam.updateWorldMatrix(true, false);
  obj.matrixWorld.decompose(p, q, s);
  cam.getWorldQuaternion(c).invert();
  p.applyMatrix4(cam.matrixWorldInverse.copy(cam.matrixWorld).invert());
  const B = r.height / 2 / Math.tan(cam.fov * Math.PI / 360), k = B / -p.z;
  return { x: r.left + r.width / 2 + p.x * k, y: r.top + r.height / 2 - p.y * k, S: s.x * k, B, q: c.multiply(q).toArray() };
}
// the arrow's ten squares: column, row
export const CELLS = [[2, 0], [2, 1], [2, 2], [0, 3], [2, 3], [4, 3], [1, 4], [2, 4], [3, 4], [2, 5]];
