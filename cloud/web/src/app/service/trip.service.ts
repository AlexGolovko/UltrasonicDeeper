import {Injectable} from '@angular/core';
import {HttpClient, HttpHeaders} from "@angular/common/http";
import {baseUrl} from "../app.config";
import {resolve} from "@angular/compiler-cli";
import {Trip} from "../model/trip";

const httpOptions = {
  headers: new HttpHeaders({'Content-Type': 'application/json'})
};

@Injectable({
  providedIn: 'root'
})
export class TripService {

  constructor(private http: HttpClient) {
  }

  loadTrips() {
    return this.http.get<Trip[]>(baseUrl + "trips", httpOptions)
  }
}
