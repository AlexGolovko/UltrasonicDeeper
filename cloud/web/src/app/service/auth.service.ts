import {Injectable} from '@angular/core';
import {HttpClient, HttpHeaders, HttpResponse} from "@angular/common/http";
import {baseUrl} from "../app.config";
import {Observable} from "rxjs";

const httpOptions = {
  headers: new HttpHeaders({'Content-Type': 'application/json'})
};


@Injectable({
  providedIn: 'root'
})
export class AuthService {
  private isLoggedIn = false;

  constructor(private http: HttpClient) {
  }

  login(username: string, password: string): Observable<HttpResponse<any>> {
    let observable = this.http.post<HttpResponse<any>>(
      baseUrl + 'auth/login',
      {
        username,
        password,
      },
      httpOptions
    );
    observable.subscribe(response => {
      this.isLoggedIn = true;
    })
    return observable
  }

  register(username: string, email: string, password: string): Observable<any> {
    return this.http.post(
      baseUrl + 'auth/signup',
      {
        username,
        email,
        password,
      },
      httpOptions
    );
  }

  logout(): Observable<any> {
    return this.http.post(baseUrl + 'auth/signout', {}, httpOptions);
  }

  isAuthenticated(): Observable<any> {
    let userObservable = this.http.get<HttpResponse<any>>(baseUrl + 'auth/user');
    userObservable.subscribe(response => {
      this.isLoggedIn = true;
    })
    return userObservable;
  }

  getIsLoggedIn(): boolean {
    return this.isLoggedIn;
  }
}
