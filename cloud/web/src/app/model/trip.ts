export interface Trip {
  sessionId: string;
  date: string;
  startSonarData: SonarData;
  endSonarData: SonarData;
}

export interface SonarData {
  depth: number;
  battery: number;
  temperature: number;
  time: string;
  latitude: number;
  longitude: number;
  altitude: number;
  accuracy: number;
}
