import {Component} from '@angular/core';
import {Router, RouterLink, RouterOutlet} from '@angular/router';
import {HttpClient} from "@angular/common/http";
import {MatToolbarRow} from "@angular/material/toolbar";
import {MatButtonToggle} from "@angular/material/button-toggle";
import {MatButton} from "@angular/material/button";
import {AuthService} from "./service/auth.service";
import {NgIf, NgSwitch} from "@angular/common";

@Component({
  selector: 'app-root',
  standalone: true,
  imports: [RouterOutlet, MatToolbarRow, MatButtonToggle, MatButton, RouterLink, NgIf, NgSwitch],
  templateUrl: './app.component.html',
  styleUrl: './app.component.css'
})
export class AppComponent {
  title = 'Deep Mapper';

  constructor(private http: HttpClient, private router: Router, public authService: AuthService) {

  }

  isVisible() {
    return !this.authService.getIsLoggedIn();
  }
}
