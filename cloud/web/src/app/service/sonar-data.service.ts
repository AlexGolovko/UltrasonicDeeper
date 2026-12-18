import {Injectable} from '@angular/core';
import {HttpClient} from "@angular/common/http";
import {baseUrl} from "../app.config";
import {SonarData} from "../model/trip";
import {Observable} from "rxjs";

@Injectable({
  providedIn: 'root'
})
export class SonarDataService {

  constructor(private http: HttpClient) {
  }

  loadTrips(param: { east: number; south: number; north: number; west: number }): Observable<SonarData[]> {
    return this.http.get<SonarData[]>(baseUrl + 'sonardatas', {params: param})
  }

  loadTripsBySession(sessionId: string) {
    return this.http.get<SonarData[]>(baseUrl + 'sonardatas/trip/' + sessionId);
  }
}
