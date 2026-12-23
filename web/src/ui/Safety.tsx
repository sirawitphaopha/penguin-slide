// หน้าสำรองเมื่อมีอะไรพัง ดีกว่าจอว่าง
import { RotateCcw } from "lucide-react";
import { Component, type ErrorInfo, type ReactNode } from "react";
import { Ice } from "./Ice";

export class Safety extends Component<{ children: ReactNode }, { broken: boolean }> {
  state = { broken: false };

  static getDerivedStateFromError() {
    return { broken: true };
  }

  componentDidCatch(error: Error, info: ErrorInfo) {
    console.error(error, info.componentStack);
  }

  render() {
    if (!this.state.broken) return this.props.children;
    return (
      <div role="alert" className="lost">
        เกมสะดุด แมพที่เก็บไว้ยังอยู่ครบ
        <Ice tone="fish" icon={RotateCcw} onClick={() => location.reload()}>
          เปิดเกมใหม่
        </Ice>
      </div>
    );
  }
}
